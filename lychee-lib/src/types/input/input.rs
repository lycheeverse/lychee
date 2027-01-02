//! Core input types and construction logic.
//!
//! The `Input` type handles the construction and validation of various input
//! sources including URLs, file paths, glob patterns, and stdin.

use super::InputResolver;
use super::content::InputContent;
use super::source::{InputSource, ResolvedInputSource};
use crate::Preprocessor;
use crate::filter::PathExcludes;
use crate::types::{FileType, RequestError, file::FileExtensions, resolver::UrlContentResolver};
use crate::{ErrorKind, LycheeResult};
use async_stream::try_stream;
use futures::stream::{Stream, StreamExt};
use log::debug;
use std::ffi::OsStr;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tokio::io::{AsyncReadExt, stdin};

/// Lychee Input with optional file hint for parsing
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Input {
    /// Origin of input
    pub source: InputSource,

    /// Hint to indicate which extractor to use
    ///
    /// If this is not provided, the extractor will be guessed from the input
    /// (e.g. file extension or URL path)
    pub file_type_hint: Option<FileType>,
}

impl Input {
    /// Construct a new `Input` source. In case the input is a `glob` pattern,
    /// `glob_ignore_case` decides whether matching files against the `glob` is
    /// case-insensitive or not
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - the input does not exist (i.e. the path is invalid)
    /// - the input cannot be parsed as a URL
    pub fn new(
        input: &str,
        file_type_hint: Option<FileType>,
        glob_ignore_case: bool,
    ) -> LycheeResult<Self> {
        let source = InputSource::new(input, glob_ignore_case)?;
        Ok(Self {
            source,
            file_type_hint,
        })
    }

    /// Convenience constructor with default settings
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - the input does not exist (i.e. the path is invalid)
    /// - the input cannot be parsed as a URL
    pub fn from_value(value: &str) -> LycheeResult<Self> {
        Self::new(value, None, false)
    }

    /// Create an `Input` from an existing `InputSource`
    ///
    /// The file type will be determined later when processing the input.
    #[must_use]
    pub const fn from_input_source(source: InputSource) -> Self {
        Self {
            source,
            file_type_hint: None,
        }
    }

    /// Retrieve the contents from the input
    ///
    /// If the input is a path, only search through files that match the given
    /// file extensions.
    ///
    /// # Errors
    ///
    /// Returns an error if the contents can not be retrieved because of an
    /// underlying I/O error (e.g. an error while making a network request or
    /// retrieving the contents from the file system)
    #[allow(
        clippy::too_many_arguments,
        reason = "https://github.com/lycheeverse/lychee/issues/1898"
    )]
    pub fn get_contents(
        self,
        skip_hidden: bool,
        skip_ignored: bool,
        follow_symlinks: bool,
        file_extensions: FileExtensions,
        resolver: UrlContentResolver,
        excluded_paths: PathExcludes,
        preprocessor: Option<Preprocessor>,
    ) -> impl Stream<Item = Result<InputContent, RequestError>> {
        try_stream! {
            let source = self.source.clone();

            let user_input_error =
                move |e: ErrorKind| RequestError::UserInputContent(source.clone(), e.into());
            let discovered_input_error =
                |e: ErrorKind| RequestError::GetInputContent(self.source.clone(), e.into());

            // Handle simple cases that don't need resolution. Also, perform
            // simple *stateful* checks for more complex input sources.
            //
            // Stateless well-formedness checks (e.g., checking glob syntax)
            // are done in InputSource::new.
            match self.source {
                InputSource::RemoteUrl(url) => {
                    yield resolver
                        .url_contents(*url)
                        .await
                        .map_err(user_input_error)?;
                    return;
                }
                InputSource::FsPath(ref path) => {
                    // We check if the file is readable before processing. This catches
                    // permission errors and missing files early.
                    let is_readable = if path.is_dir() {
                        path.read_dir()
                            .map(|_| ())
                            .map_err(|e| ErrorKind::DirTraversal(ignore::Error::Io(e)))
                    } else {
                        // We check existence without opening the file to avoid issues with
                        // pipes and special files. This does not validate permissions.
                        path.metadata()
                            .map(|_| ())
                            .map_err(|e| ErrorKind::ReadFileInput(e, path.clone()))
                    };
                    is_readable.map_err(user_input_error)?;
                }
                InputSource::Stdin => {
                    yield Self::stdin_content(self.file_type_hint)
                        .await
                        .map_err(user_input_error)?;
                    return;
                }
                InputSource::String(ref s) => {
                    yield Self::string_content(s, self.file_type_hint);
                    return;
                }
                _ => {}
            }

            // Handle complex cases that need resolution (FsPath, FsGlob)
            let mut sources_stream = InputResolver::resolve(
                &self,
                file_extensions,
                skip_hidden,
                skip_ignored,
                follow_symlinks,
                &excluded_paths,
            );

            let mut sources_empty = true;

            while let Some(source_result) = sources_stream.next().await {
                match source_result {
                    Ok(source) => {
                        let content_result = match source {
                            ResolvedInputSource::FsPath(path) => {
                                Self::path_content(&path, preprocessor.as_ref(), self.file_type_hint).await
                            },
                            ResolvedInputSource::RemoteUrl(url) => {
                                resolver.url_contents(*url).await
                            }
                            ResolvedInputSource::Stdin => {
                                Self::stdin_content(self.file_type_hint).await
                            }
                            ResolvedInputSource::String(s) => {
                                Ok(Self::string_content(&s, self.file_type_hint))
                            }
                        };

                        match content_result {
                            Err(e) if matches!(&e, ErrorKind::ReadFileInput(io_err, _) if io_err.kind() == std::io::ErrorKind::InvalidData) =>
                            {
                                // If the file contains invalid UTF-8 (e.g. binary), we skip it
                                if let ErrorKind::ReadFileInput(_, path) = &e {
                                    log::warn!(
                                        "Skipping file with invalid UTF-8 content: {}",
                                        path.display()
                                    );
                                }
                            }
                            Err(e) => Err(discovered_input_error(e))?,
                            Ok(content) => {
                                sources_empty = false;
                                yield content
                            }
                        }
                    }
                    Err(e) => Err(discovered_input_error(e))?,
                }
            }

            if sources_empty {
                log::warn!("{}: No files found for this input source", self.source);
            }
        }
    }

    /// Retrieve all sources from this input. The output depends on the type of
    /// input:
    ///
    /// - Remote URLs are returned as is, in their full form
    /// - Glob patterns are expanded and each matched entry is returned
    /// - Absolute or relative filepaths are returned as-is
    /// - Stdin input is returned as the special string `<stdin>`
    /// - A raw string input is returned as the special string `<raw string>`
    ///
    /// # Errors
    ///
    /// Returns an error if [`InputResolver::resolve`] returns an error.
    pub fn get_sources(
        self,
        file_extensions: FileExtensions,
        skip_hidden: bool,
        skip_ignored: bool,
        follow_symlinks: bool,
        excluded_paths: &PathExcludes,
    ) -> impl Stream<Item = LycheeResult<String>> {
        InputResolver::resolve(
            &self,
            file_extensions,
            skip_hidden,
            skip_ignored,
            follow_symlinks,
            excluded_paths,
        )
        .map(|res| {
            res.map(|src| match src {
                ResolvedInputSource::FsPath(path) => path.to_string_lossy().to_string(),
                ResolvedInputSource::RemoteUrl(url) => url.to_string(),
                ResolvedInputSource::Stdin => "<stdin>".to_string(),
                ResolvedInputSource::String(_) => "<raw string>".to_string(),
            })
        })
    }

    /// Get the content for a given path.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read
    /// or [`Preprocessor`] failed
    pub async fn path_content<P: Into<PathBuf> + AsRef<Path> + Clone>(
        path: P,
        preprocessor: Option<&Preprocessor>,
        file_type_hint: Option<FileType>,
    ) -> LycheeResult<InputContent> {
        let path = path.into();
        let content = Self::get_content(&path, preprocessor).await?;

        let ext = path.extension().and_then(OsStr::to_str);
        let file_type = ext
            .and_then(FileType::from_extension)
            .or(file_type_hint)
            .unwrap_or_default();

        Ok(InputContent {
            file_type,
            source: ResolvedInputSource::FsPath(path),
            content,
        })
    }

    /// Create `InputContent` from stdin.
    ///
    /// # Errors
    ///
    /// Returns an error if stdin cannot be read
    pub async fn stdin_content(file_type_hint: Option<FileType>) -> LycheeResult<InputContent> {
        let mut content = String::new();
        let mut stdin = stdin();

        if std::io::stdin().is_terminal() {
            // useful info when nothing piped and process blocks
            debug!("Reading content from stdin");
        }
        stdin.read_to_string(&mut content).await?;

        let input_content = InputContent {
            source: ResolvedInputSource::Stdin,
            file_type: file_type_hint.unwrap_or_default(),
            content,
        };

        Ok(input_content)
    }

    /// Create `InputContent` from a string.
    #[must_use]
    pub fn string_content(s: &str, file_type_hint: Option<FileType>) -> InputContent {
        InputContent::from_string(s, file_type_hint.unwrap_or_default())
    }

    /// Get content of file.
    /// Get preprocessed file content if [`Preprocessor`] is [`Some`]
    async fn get_content(
        path: &PathBuf,
        preprocessor: Option<&Preprocessor>,
    ) -> LycheeResult<String> {
        if let Some(pre) = preprocessor {
            pre.process(path)
        } else {
            Ok(tokio::fs::read_to_string(path)
                .await
                .map_err(|e| ErrorKind::ReadFileInput(e, path.clone()))?)
        }
    }
}

impl FromStr for Input {
    type Err = crate::ErrorKind;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_value(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::PathExcludes;

    /// A standalone function to allow for easier testing of path exclusion logic
    pub fn is_excluded_path(excluded_paths: &PathExcludes, path: &Path) -> bool {
        excluded_paths.is_match(&path.to_string_lossy())
    }

    #[test]
    fn test_input_handles_real_relative_paths() {
        let test_file = "./Cargo.toml";
        let path = Path::new(test_file);

        assert!(path.exists());
        assert!(path.is_relative());

        let input = Input::new(test_file, None, false);
        assert!(input.is_ok());
        assert!(matches!(
            input,
            Ok(Input {
                source: InputSource::FsPath(PathBuf { .. }),
                file_type_hint: None,
            })
        ));
    }

    #[test]
    fn test_input_handles_nonexistent_relative_paths() {
        let test_file = "./nonexistent/relative/path";
        let path = Path::new(test_file);

        assert!(!path.exists());
        assert!(path.is_relative());

        let input = Input::from_value(test_file);
        assert!(input.is_err());
        assert!(matches!(input, Err(ErrorKind::InvalidInput(_))));
    }

    #[cfg(unix)]
    struct SymlinkFixture {
        _dir: tempfile::TempDir,
        input: Input,
        contents: std::collections::HashSet<String>,
        all_contents: std::collections::HashSet<String>,
        paths: std::collections::HashSet<PathBuf>,
        all_paths: std::collections::HashSet<PathBuf>,
    }

    #[cfg(unix)]
    fn setup_symlink_fixture() -> SymlinkFixture {
        let outer = tempfile::tempdir().unwrap();
        let target_dir = outer.path().join("targets");
        std::fs::create_dir(&target_dir).unwrap();
        let inner_target = target_dir.join("inner.md");
        let file_target = outer.path().join("file_target.md");
        std::fs::write(&inner_target, "content of symlinked dir file").unwrap();
        std::fs::write(&file_target, "content of symlinked file").unwrap();

        let input_dir = outer.path().join("input");
        std::fs::create_dir(&input_dir).unwrap();
        let normal_file = input_dir.join("normal.md");
        std::fs::write(&normal_file, "content of normal file").unwrap();
        std::os::unix::fs::symlink(&target_dir, input_dir.join("linked_dir")).unwrap();
        std::os::unix::fs::symlink(&file_target, input_dir.join("linked_file.md")).unwrap();

        let normal_content = std::fs::read_to_string(&normal_file).unwrap();
        SymlinkFixture {
            input: Input::from_value(&input_dir.to_string_lossy()).unwrap(),
            contents: std::collections::HashSet::from([normal_content.clone()]),
            all_contents: std::collections::HashSet::from([
                normal_content,
                "content of symlinked dir file".to_string(),
                "content of symlinked file".to_string(),
            ]),
            paths: std::collections::HashSet::from([normal_file.canonicalize().unwrap()]),
            all_paths: std::collections::HashSet::from([
                normal_file.canonicalize().unwrap(),
                inner_target.canonicalize().unwrap(),
                file_target.canonicalize().unwrap(),
            ]),
            _dir: outer,
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_get_contents_follow_symlinks_controls_symlink_files() {
        let fixture = setup_symlink_fixture();
        for (follow_symlinks, expected) in [(false, fixture.contents), (true, fixture.all_contents)]
        {
            let contents: Vec<String> = fixture
                .input
                .clone()
                .get_contents(
                    false,
                    false,
                    follow_symlinks,
                    FileType::default_extensions(),
                    UrlContentResolver::default(),
                    PathExcludes::empty(),
                    None,
                )
                .map(|res| res.map(|c| c.content))
                .collect::<Vec<_>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            assert_eq!(
                contents
                    .into_iter()
                    .collect::<std::collections::HashSet<_>>(),
                expected,
                "get_contents mismatch for follow_symlinks={follow_symlinks}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_get_sources_follow_symlinks_controls_symlink_paths() {
        let fixture = setup_symlink_fixture();
        for (follow_symlinks, expected) in [(false, fixture.paths), (true, fixture.all_paths)] {
            let sources: Vec<PathBuf> = fixture
                .input
                .clone()
                .get_sources(
                    FileType::default_extensions(),
                    false,
                    false,
                    follow_symlinks,
                    &PathExcludes::empty(),
                )
                .map(|s| std::fs::canonicalize(s.unwrap()).unwrap())
                .collect::<Vec<_>>()
                .await;
            assert_eq!(
                sources
                    .into_iter()
                    .collect::<std::collections::HashSet<_>>(),
                expected,
                "get_sources mismatch for follow_symlinks={follow_symlinks}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_glob_file_read_errors_are_reported() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let bad_path = dir.path().join("unreadable.md");
        tokio::fs::write(&bad_path, "https://github.com/lycheeverse/lychee")
            .await
            .unwrap();
        std::fs::set_permissions(&bad_path, std::fs::Permissions::from_mode(0o000)).unwrap();

        let glob_pattern = dir.path().join("*.md").to_string_lossy().to_string();
        let input = Input::from_value(&glob_pattern).unwrap();
        let contents: Vec<_> = input
            .get_contents(
                false,
                false,
                false,
                FileType::default_extensions(),
                UrlContentResolver::default(),
                PathExcludes::empty(),
                None,
            )
            .collect::<Vec<_>>()
            .await;

        std::fs::set_permissions(&bad_path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            contents.len(),
            1,
            "unreadable file must yield one error item"
        );
        let Err(err) = contents.into_iter().next().unwrap() else {
            panic!("expected read error for unreadable glob input file, got Ok content");
        };
        assert!(
            matches!(err.error(), ErrorKind::ReadFileInput(e, _)
                if e.kind() == std::io::ErrorKind::PermissionDenied),
            "expected ReadFileInput permission error"
        );
    }

    #[test]
    fn test_no_exclusions() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_excluded_path(&PathExcludes::empty(), dir.path()));
    }

    #[test]
    fn test_excluded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let excludes = PathExcludes::new([path.to_string_lossy()]).unwrap();
        assert!(is_excluded_path(&excludes, path));
    }

    #[test]
    fn test_excluded_subdir() {
        let parent_dir = tempfile::tempdir().unwrap();
        let parent = parent_dir.path();
        let child_dir = tempfile::tempdir_in(parent).unwrap();
        let child = child_dir.path();

        let excludes = PathExcludes::new([parent.to_string_lossy()]).unwrap();
        assert!(is_excluded_path(&excludes, child));
    }

    #[test]
    fn test_url_without_scheme() {
        let input = Input::from_value("example.com");
        assert!(matches!(input, Err(ErrorKind::InvalidInput(_))));
        if let Err(error) = input {
            let error_msg = error.to_string();
            assert!(error_msg.contains("Use full URL"));
        }
    }

    // Ensure that a Windows file path is not mistaken for a URL.
    #[cfg(windows)]
    #[test]
    fn test_windows_style_filepath_not_existing() {
        let input = Input::from_value("C:\\example\\project\\here");
        assert!(input.is_err());
        let input = input.unwrap_err();

        match input {
            ErrorKind::InvalidInput(_) => (),
            _ => panic!("Should have received InvalidInput error, got: {input:?}"),
        }
    }

    // Ensure that a Windows-style file path to an existing file is recognized
    #[cfg(windows)]
    #[test]
    fn test_windows_style_filepath_existing() {
        use std::env::temp_dir;
        use tempfile::NamedTempFile;

        let dir = temp_dir();
        let file = NamedTempFile::new_in(dir).unwrap();
        let path = file.path();
        let input = Input::from_value(path.to_str().unwrap()).unwrap();

        match input.source {
            InputSource::FsPath(_) => (),
            _ => panic!("Input source should be FsPath but was not"),
        }
    }

    #[test]
    fn test_url_scheme_check_succeeding() {
        // Valid http and https URLs
        assert!(matches!(
            Input::from_value("http://example.com"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("https://example.com"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("http://subdomain.example.com/path?query=value",),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("https://example.com:8080"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
    }

    #[test]
    fn test_url_scheme_check_passing() {
        // Valid schemes should be accepted (future compatibility)
        assert!(matches!(
            Input::from_value("ftp://example.com"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("httpx://example.com"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("file:///path/to/file"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
        assert!(matches!(
            Input::from_value("mailto:user@example.com"),
            Ok(Input {
                source: InputSource::RemoteUrl(_),
                ..
            })
        ));
    }

    #[test]
    fn test_non_url_inputs() {
        // Non-URL inputs
        assert!(matches!(
            Input::from_value("./local/path"),
            Err(ErrorKind::InvalidInput(_))
        ));
        assert!(matches!(
            Input::from_value("*.md"),
            Ok(Input {
                source: InputSource::FsGlob { .. },
                ..
            })
        ));
        // Assuming the current directory exists
        assert!(matches!(
            Input::from_value("."),
            Ok(Input {
                source: InputSource::FsPath(_),
                ..
            })
        ));
    }
}
