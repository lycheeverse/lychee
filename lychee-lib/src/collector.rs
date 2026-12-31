use crate::Preprocessor;
use crate::filter::PathExcludes;
use crate::ratelimit::HostPool;
use crate::types::resolver::UrlContentResolver;
use crate::{
    BaseInfo, Input, LycheeResult, Request, RequestError, basic_auth::BasicAuthExtractor,
    extract::Extractor, types::FileExtensions, types::uri::raw::RawUri, utils::request,
};
use futures::TryStreamExt;
use futures::{
    StreamExt,
    stream::{self, Stream},
};
use http::HeaderMap;
use log::warn;
use par_stream::ParStreamExt;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Collector keeps the state of link collection
/// It drives the link extraction from inputs
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone)]
pub struct Collector {
    basic_auth_extractor: Option<BasicAuthExtractor>,
    skip_missing_inputs: bool,
    skip_ignored: bool,
    skip_hidden: bool,
    include_verbatim: bool,
    include_wikilinks: bool,
    use_html5ever: bool,
    root_dir: Option<PathBuf>,
    base: BaseInfo,
    excluded_paths: PathExcludes,
    /// Custom headers forwarded to the resolver for remote input fetches.
    /// Note: when a `host_pool` is set, per-host headers configured there
    /// take precedence over these global headers for known hosts.
    headers: HeaderMap,
    /// Shared host pool used to fetch remote input documents.
    ///
    /// Using the same pool as the link checker means that input URL fetches
    /// use the configured user-agent, TLS settings, cookies, per-host rate
    /// limits, and custom headers.
    host_pool: Arc<HostPool>,
    preprocessor: Option<Preprocessor>,
}

impl Default for Collector {
    /// # Panics
    ///
    /// We call [`Collector::new()`] which can panic in certain scenarios.
    ///
    /// Use `Collector::new()` instead if you need to handle
    /// [`ClientBuilder`](crate::ClientBuilder) errors gracefully.
    fn default() -> Self {
        Collector {
            basic_auth_extractor: None,
            skip_missing_inputs: false,
            include_verbatim: false,
            include_wikilinks: false,
            use_html5ever: false,
            skip_hidden: true,
            skip_ignored: true,
            root_dir: None,
            base: BaseInfo::none(),
            headers: HeaderMap::new(),
            host_pool: Arc::new(HostPool::default()),
            excluded_paths: PathExcludes::empty(),
            preprocessor: None,
        }
    }
}

impl Collector {
    /// Create a new collector with an empty cache
    ///
    /// # Errors
    ///
    /// Returns an `Err` if the `root_dir` is not a valid path
    /// or if the reqwest `Client` fails to build
    pub fn new(root_dir: Option<PathBuf>, base: BaseInfo) -> LycheeResult<Self> {
        // HACK: if root-dir and base-url are given together and the base is a full file path,
        // then join the root dir onto the base to match old behaviour.........
        let (root_dir, base) = match (root_dir, base) {
            (Some(root_dir), BaseInfo::Full { origin, path })
                if origin.scheme() == "file" && path.is_empty() =>
            {
                let root_dir = root_dir
                    .strip_prefix("/")
                    .map(Path::to_path_buf)
                    .unwrap_or(root_dir)
                    .join("");

                match origin.to_file_path() {
                    Ok(base_path) => (Some(base_path.join(root_dir)), BaseInfo::full(origin, path)),
                    Err(()) => (Some(root_dir), BaseInfo::full(origin, path)),
                }
            }
            (Some(root_dir), base) => {
                let root_dir = std::path::absolute(&root_dir).unwrap_or(root_dir);

                if !root_dir.exists() {
                    warn!("Root dir '{}' does not exist", root_dir.to_string_lossy());
                } else if !root_dir.is_dir() {
                    warn!("Root dir '{}' not a directory", root_dir.to_string_lossy());
                }
                (Some(root_dir), base)
            }
            (None, base) => (None, base),
        };
        Ok(Collector {
            basic_auth_extractor: None,
            skip_missing_inputs: false,
            include_verbatim: false,
            include_wikilinks: false,
            use_html5ever: false,
            skip_hidden: true,
            skip_ignored: true,
            preprocessor: None,
            headers: HeaderMap::new(),
            host_pool: Arc::new(HostPool::default()),
            excluded_paths: PathExcludes::empty(),
            root_dir,
            base,
        })
    }

    /// Skip missing input files (default is to error if they don't exist)
    #[must_use]
    pub const fn skip_missing_inputs(mut self, yes: bool) -> Self {
        self.skip_missing_inputs = yes;
        self
    }

    /// Skip files that are hidden
    #[must_use]
    pub const fn skip_hidden(mut self, yes: bool) -> Self {
        self.skip_hidden = yes;
        self
    }

    /// Skip files that are ignored
    #[must_use]
    pub const fn skip_ignored(mut self, yes: bool) -> Self {
        self.skip_ignored = yes;
        self
    }

    /// Set headers to use when resolving input URLs
    #[must_use]
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        self.headers = headers;
        self
    }

    /// Set the [`HostPool`] to use when fetching remote input URLs.
    ///
    /// Pass the pool from a fully-configured [`crate::Client`] so that input
    /// fetches share the same user-agent, TLS settings, cookies, per-host
    /// rate limits and headers as regular link checks:
    ///
    /// ```
    /// # use lychee_lib::{BaseInfo, ClientBuilder, Collector, ErrorKind};
    /// let client = ClientBuilder::builder().build().client()?;
    /// let collector = Collector::new(None, BaseInfo::none())?
    ///     .host_pool(client.host_pool());
    /// # Ok::<(), ErrorKind>(())
    /// ```
    #[must_use]
    pub fn host_pool(mut self, host_pool: Arc<HostPool>) -> Self {
        self.host_pool = host_pool;
        self
    }

    /// Use `html5ever` to parse HTML instead of `html5gum`.
    #[must_use]
    pub const fn use_html5ever(mut self, yes: bool) -> Self {
        self.use_html5ever = yes;
        self
    }

    /// Skip over links in verbatim sections (like Markdown code blocks)
    #[must_use]
    pub const fn include_verbatim(mut self, yes: bool) -> Self {
        self.include_verbatim = yes;
        self
    }

    /// Check WikiLinks in Markdown files
    #[allow(clippy::doc_markdown)]
    #[must_use]
    pub const fn include_wikilinks(mut self, yes: bool) -> Self {
        self.include_wikilinks = yes;
        self
    }

    /// Configure a file [`Preprocessor`]
    #[must_use]
    pub fn preprocessor(mut self, preprocessor: Option<Preprocessor>) -> Self {
        self.preprocessor = preprocessor;
        self
    }

    /// Pass a [`BasicAuthExtractor`] which is capable to match found
    /// URIs to basic auth credentials. These credentials get passed to the
    /// request in question.
    #[must_use]
    #[allow(clippy::missing_const_for_fn)]
    pub fn basic_auth_extractor(mut self, extractor: BasicAuthExtractor) -> Self {
        self.basic_auth_extractor = Some(extractor);
        self
    }

    /// Configure which paths to exclude
    #[must_use]
    pub fn excluded_paths(mut self, excluded_paths: PathExcludes) -> Self {
        self.excluded_paths = excluded_paths;
        self
    }

    /// Convenience method to fetch all unique links from inputs
    /// with the default extensions.
    pub fn collect_links(
        self,
        inputs: HashSet<Input>,
    ) -> impl Stream<Item = Result<Request, RequestError>> {
        self.collect_links_from_file_types(inputs, crate::types::FileType::default_extensions())
    }

    /// Fetch all unique links from inputs
    /// All relative URLs get prefixed with `base` (if given).
    /// (This can be a directory or a base URL)
    ///
    /// # Errors
    ///
    /// Will return `Err` if links cannot be extracted from an input
    pub fn collect_links_from_file_types(
        self,
        inputs: HashSet<Input>,
        extensions: FileExtensions,
    ) -> impl Stream<Item = Result<Request, RequestError>> {
        let skip_missing_inputs = self.skip_missing_inputs;
        let skip_hidden = self.skip_hidden;
        let skip_ignored = self.skip_ignored;
        let global_base = self.base;
        let excluded_paths = self.excluded_paths;

        let resolver = UrlContentResolver {
            basic_auth_extractor: self.basic_auth_extractor.clone(),
            headers: self.headers.clone(),
            host_pool: self.host_pool,
        };

        let extractor = Extractor::new(
            self.use_html5ever,
            self.include_verbatim,
            self.include_wikilinks,
        );

        stream::iter(inputs)
            .par_then_unordered(None, move |input| {
                let extensions = extensions.clone();
                let resolver = resolver.clone();
                let excluded_paths = excluded_paths.clone();
                let preprocessor = self.preprocessor.clone();

                async move {
                    input.get_contents(
                        skip_missing_inputs,
                        skip_hidden,
                        skip_ignored,
                        extensions,
                        resolver,
                        excluded_paths,
                        preprocessor,
                    )
                }
            })
            .flatten()
            .par_then_unordered(None, move |content| {
                let global_base = global_base.clone();
                let root_dir = self.root_dir.clone();
                async move {
                    let content = content?;
                    let uris: Vec<RawUri> = extractor.extract(&content);
                    let requests = request::create(
                        uris,
                        &content.source,
                        content.file_type,
                        root_dir.as_deref(),
                        &global_base,
                    );
                    Result::Ok(stream::iter(requests))
                }
            })
            .try_flatten()
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::str::FromStr;
    use std::{collections::HashSet, convert::TryFrom, fs::File, io::Write};
    use test_utils::{load_fixture, mail, mock_server, website};

    use http::StatusCode;
    use reqwest::Url;

    use super::*;
    use crate::{
        LycheeResult, Uri,
        filter::PathExcludes,
        types::{FileType, Input, InputSource},
    };

    // Helper function to run the collector on the given inputs
    async fn collect(
        inputs: HashSet<Input>,
        root_dir: Option<PathBuf>,
        base: BaseInfo,
    ) -> LycheeResult<HashSet<Uri>> {
        let responses = Collector::new(root_dir, base)?.collect_links(inputs);
        Ok(responses.map(|r| r.unwrap().uri).collect().await)
    }

    /// Helper function for collecting verbatim links
    ///
    /// A verbatim link is a link that is not parsed by the HTML parser.
    /// For example, a link in a code block or a script tag.
    async fn collect_verbatim(
        inputs: HashSet<Input>,
        root_dir: Option<PathBuf>,
        base: BaseInfo,
        extensions: FileExtensions,
    ) -> LycheeResult<HashSet<Uri>> {
        let responses = Collector::new(root_dir, base)?
            .include_verbatim(true)
            .collect_links_from_file_types(inputs, extensions);
        Ok(responses.map(|r| r.unwrap().uri).collect().await)
    }

    const TEST_STRING: &str = "http://test-string.com";
    const TEST_URL: &str = "https://test-url.org";
    const TEST_FILE: &str = "https://test-file.io";
    const TEST_GLOB_1: &str = "https://test-glob-1.io";
    const TEST_GLOB_2_MAIL: &str = "test@glob-2.io";

    #[tokio::test]
    async fn test_file_without_extension_is_plaintext() -> LycheeResult<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        // Treat as plaintext file (no extension)
        let file_path = temp_dir.path().join("README");
        let _file = File::create(&file_path).unwrap();
        let input = Input::new(&file_path.as_path().display().to_string(), None, true)?;
        let contents: Vec<_> = input
            .get_contents(
                true,
                true,
                true,
                FileType::default_extensions(),
                UrlContentResolver::default(),
                PathExcludes::empty(),
                None,
            )
            .collect::<Vec<_>>()
            .await;

        assert_eq!(contents.len(), 1);
        assert_eq!(contents[0].as_ref().unwrap().file_type, FileType::Plaintext);
        Ok(())
    }

    #[tokio::test]
    async fn test_url_without_extension_is_html() -> LycheeResult<()> {
        let input = Input::new("https://example.com/", None, true)?;
        let contents: Vec<_> = input
            .get_contents(
                true,
                true,
                true,
                FileType::default_extensions(),
                UrlContentResolver::default(),
                PathExcludes::empty(),
                None,
            )
            .collect::<Vec<_>>()
            .await;

        assert_eq!(contents.len(), 1);
        assert_eq!(contents[0].as_ref().unwrap().file_type, FileType::Html);
        Ok(())
    }

    #[tokio::test]
    async fn test_collect_links() -> LycheeResult<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_dir_path = temp_dir.path();

        let file_path = temp_dir_path.join("f");
        let file_glob_1_path = temp_dir_path.join("glob-1");
        let file_glob_2_path = temp_dir_path.join("glob-2");

        let mut file = File::create(&file_path).unwrap();
        let mut file_glob_1 = File::create(file_glob_1_path).unwrap();
        let mut file_glob_2 = File::create(file_glob_2_path).unwrap();

        writeln!(file, "{TEST_FILE}").unwrap();
        writeln!(file_glob_1, "{TEST_GLOB_1}").unwrap();
        writeln!(file_glob_2, "{TEST_GLOB_2_MAIL}").unwrap();

        let mock_server = mock_server!(StatusCode::OK, set_body_string(TEST_URL));

        let inputs = HashSet::from_iter([
            Input::from_input_source(InputSource::String(Cow::Borrowed(TEST_STRING))),
            Input::from_input_source(InputSource::RemoteUrl(Box::new(
                Url::parse(&mock_server.uri())
                    .map_err(|e| (mock_server.uri(), e))
                    .unwrap(),
            ))),
            Input::from_input_source(InputSource::FsPath(file_path)),
            Input::from_input_source(InputSource::FsGlob {
                pattern: glob::Pattern::new(&temp_dir_path.join("glob*").to_string_lossy())?,
                ignore_case: true,
            }),
        ]);

        let links = collect_verbatim(
            inputs,
            None,
            BaseInfo::none(),
            FileType::default_extensions(),
        )
        .await
        .ok()
        .unwrap();

        let expected_links = HashSet::from_iter([
            website!(TEST_STRING),
            website!(TEST_URL),
            website!(TEST_FILE),
            website!(TEST_GLOB_1),
            mail!(TEST_GLOB_2_MAIL),
        ]);

        assert_eq!(links, expected_links);

        Ok(())
    }

    #[tokio::test]
    async fn test_collect_xml_decodes_url_entities() -> LycheeResult<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("feed.xml");
        std::fs::write(
            &file_path,
            r#"<feed>
                <loc>https://example.com/sitemap?a=1&amp;b=2</loc>
                <link>https://example.com/rss?a=1&amp;b=2</link>
                <link href="https://example.com/atom?a=1&amp;b=2"/>
                <link href="https://example.com/numeric?a=1&#38;b=2"/>
                <link href="relative?a=1&amp;b=2"/>
                <link href="https://example.com/once?a=1&amp;amp;b=2"/>
            </feed>"#,
        )
        .unwrap();
        let inputs = HashSet::from([Input::from_input_source(InputSource::FsPath(file_path))]);
        let base = BaseInfo::try_from("https://example.com/base/")?;
        let links = collect(inputs, None, base).await?;

        assert_eq!(
            links,
            HashSet::from([
                website!("https://example.com/sitemap?a=1&b=2"),
                website!("https://example.com/rss?a=1&b=2"),
                website!("https://example.com/atom?a=1&b=2"),
                website!("https://example.com/numeric?a=1&b=2"),
                website!("https://example.com/base/relative?a=1&b=2"),
                website!("https://example.com/once?a=1&amp;b=2"),
            ])
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_collect_xml_preserves_unrecognized_entities() -> LycheeResult<()> {
        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                r#"<feed>
                    <link href="https://example.com/unknown?a=1&unknown;b=2"/>
                    <link href="https://example.com/bare?a=1&b=2"/>
                </feed>"#,
            )),
            file_type_hint: Some(FileType::Xml),
        };

        let links = collect(HashSet::from([input]), None, BaseInfo::none()).await?;
        assert_eq!(
            links,
            HashSet::from([
                website!("https://example.com/unknown?a=1&unknown;b=2"),
                website!("https://example.com/bare?a=1&b=2"),
            ])
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_collect_plaintext_preserves_url_entities() -> LycheeResult<()> {
        let input = Input {
            source: InputSource::String(Cow::Borrowed("https://example.com/?a=1&amp;b=2")),
            file_type_hint: Some(FileType::Plaintext),
        };

        let links = collect(HashSet::from([input]), None, BaseInfo::none()).await?;
        assert_eq!(
            links,
            HashSet::from([website!("https://example.com/?a=1&amp;b=2")])
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_collect_xml_errors_preserve_raw_url() -> LycheeResult<()> {
        const RAW_URL: &str = "https://example.com:invalid/?a=1&amp;b=2";
        let xml = format!(r#"<link href="{RAW_URL}"/>"#);
        let input = Input {
            source: InputSource::String(Cow::Owned(xml)),
            file_type_hint: Some(FileType::Xml),
        };
        let errors: Vec<_> = Collector::new(None, BaseInfo::none())?
            .collect_links(HashSet::from([input]))
            .map(Result::unwrap_err)
            .collect()
            .await;

        let [RequestError::CreateRequestItem(raw_uri, _, _)] = errors.as_slice() else {
            panic!("Expected a request error, got {errors:?}");
        };
        assert_eq!(raw_uri.text, RAW_URL);
        assert!(errors[0].to_string().contains(RAW_URL));
        Ok(())
    }

    #[tokio::test]
    async fn test_collect_markdown_links() {
        let base = BaseInfo::from_str("https://github.com/hello-rust/lychee/").unwrap();
        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                "This is [a test](https://endler.dev). This is a relative link test [Relative Link Test](relative_link)",
            )),
            file_type_hint: Some(FileType::Markdown),
        };
        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();

        let expected_links = HashSet::from_iter([
            website!("https://endler.dev"),
            website!("https://github.com/hello-rust/lychee/relative_link"),
        ]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_collect_html_links() {
        let base = BaseInfo::from_str("https://github.com/lycheeverse/").unwrap();
        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                r#"<html>
                <div class="row">
                    <a href="https://github.com/lycheeverse/lychee/">
                    <a href="blob/master/README.md">README</a>
                </div>
            </html>"#,
            )),
            file_type_hint: Some(FileType::Html),
        };
        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();

        let expected_links = HashSet::from_iter([
            website!("https://github.com/lycheeverse/lychee/"),
            website!("https://github.com/lycheeverse/blob/master/README.md"),
        ]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_collect_html_srcset() {
        let base = BaseInfo::from_str("https://example.com/").unwrap();
        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                r#"
            <img
                src="/static/image.png"
                srcset="
                /static/image300.png  300w,
                /static/image600.png  600w,
                "
            />
          "#,
            )),
            file_type_hint: Some(FileType::Html),
        };
        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();

        let expected_links = HashSet::from_iter([
            website!("https://example.com/static/image.png"),
            website!("https://example.com/static/image300.png"),
            website!("https://example.com/static/image600.png"),
        ]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_markdown_internal_url() {
        let base = BaseInfo::from_str("https://localhost.com/").unwrap();

        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                "This is [an internal url](@/internal.md)
        This is [an internal url](@/internal.markdown)
        This is [an internal url](@/internal.markdown#example)
        This is [an internal url](@/internal.md#example)",
            )),
            file_type_hint: Some(FileType::Markdown),
        };
        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();

        let expected = HashSet::from_iter([
            website!("https://localhost.com/@/internal.md"),
            website!("https://localhost.com/@/internal.markdown"),
            website!("https://localhost.com/@/internal.md#example"),
            website!("https://localhost.com/@/internal.markdown#example"),
        ]);

        assert_eq!(links, expected);
    }

    #[tokio::test]
    async fn test_extract_html5_not_valid_xml_relative_links() {
        let base = BaseInfo::from_str("https://example.com").unwrap();
        let input = load_fixture!("TEST_HTML5.html");

        let input = Input {
            source: InputSource::String(Cow::Owned(input)),
            file_type_hint: Some(FileType::Html),
        };
        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();

        let expected_links = HashSet::from_iter([
            // the body links wouldn't be present if the file was parsed strictly as XML
            website!("https://example.com/body/a"),
            website!("https://example.com/body/div_empty_a"),
            website!("https://example.com/css/style_full_url.css"),
            website!("https://example.com/css/style_relative_url.css"),
            website!("https://example.com/head/home"),
            website!("https://example.com/images/icon.png"),
        ]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_relative_url_with_base_extracted_from_input() {
        let contents = r#"<html>
            <div class="row">
                <a href="https://github.com/lycheeverse/lychee/">GitHub</a>
                <a href="/about">About</a>
            </div>
        </html>"#;
        let mock_server = mock_server!(StatusCode::OK, set_body_string(contents));

        let server_uri = Url::parse(&mock_server.uri()).unwrap();

        let input = Input::from_input_source(InputSource::RemoteUrl(Box::new(server_uri.clone())));

        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, BaseInfo::none()).await.ok().unwrap();

        let expected_urls = HashSet::from_iter([
            website!("https://github.com/lycheeverse/lychee/"),
            website!(&format!("{server_uri}about")),
        ]);

        assert_eq!(links, expected_urls);
    }

    #[tokio::test]
    async fn test_email_with_query_params() {
        let input = Input::from_input_source(InputSource::String(Cow::Borrowed(
            "This is a mailto:user@example.com?subject=Hello link",
        )));

        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, BaseInfo::none()).await.ok().unwrap();

        let expected_links = HashSet::from_iter([mail!("user@example.com")]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_user_agent_is_sent_for_remote_input_url() {
        use wiremock::matchers::{header, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let mock_server = MockServer::start().await;
        let uri = Uri::try_from("https://example.com").unwrap();

        Mock::given(method("GET"))
            .and(path("/"))
            .and(header("user-agent", "test-agent/1.0"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(format!(r#"<a href="{uri}">Link</a>"#)),
            )
            .expect(1)
            .mount(&mock_server)
            .await;

        let url = Url::parse(&mock_server.uri()).unwrap();
        let inputs = std::collections::HashSet::from_iter([Input {
            source: InputSource::RemoteUrl(Box::new(url)),
            file_type_hint: Some(FileType::Html),
        }]);

        let client = crate::ClientBuilder::builder()
            .user_agent("test-agent/1.0".to_string())
            .build()
            .client()
            .unwrap();

        let links = Collector::new(None, BaseInfo::none())
            .unwrap()
            .host_pool(client.host_pool())
            .collect_links_from_file_types(inputs, crate::FileExtensions::default())
            .map(|r| r.unwrap().uri)
            .collect::<std::collections::HashSet<_>>()
            .await;

        assert_eq!(links, HashSet::from([uri]));
    }

    #[tokio::test]
    async fn test_multiple_remote_urls() {
        let mock_server_1 = mock_server!(
            StatusCode::OK,
            set_body_string(r#"<a href="relative.html">Link</a>"#)
        );
        let mock_server_2 = mock_server!(
            StatusCode::OK,
            set_body_string(r#"<a href="relative.html">Link</a>"#)
        );

        let inputs = HashSet::from_iter([
            Input {
                source: InputSource::RemoteUrl(Box::new(
                    Url::parse(&format!(
                        "{}/foo/index.html",
                        mock_server_1.uri().trim_end_matches('/')
                    ))
                    .unwrap(),
                )),
                file_type_hint: Some(FileType::Html),
            },
            Input {
                source: InputSource::RemoteUrl(Box::new(
                    Url::parse(&format!(
                        "{}/bar/index.html",
                        mock_server_2.uri().trim_end_matches('/')
                    ))
                    .unwrap(),
                )),
                file_type_hint: Some(FileType::Html),
            },
        ]);

        let links = collect(inputs, None, BaseInfo::none()).await.ok().unwrap();

        let expected_links = HashSet::from_iter([
            website!(&format!(
                "{}/foo/relative.html",
                mock_server_1.uri().trim_end_matches('/')
            )),
            website!(&format!(
                "{}/bar/relative.html",
                mock_server_2.uri().trim_end_matches('/')
            )),
        ]);

        assert_eq!(links, expected_links);
    }

    #[tokio::test]
    async fn test_file_path_with_base() {
        let base = BaseInfo::from_str("/path/to/root").unwrap();

        let input = Input {
            source: InputSource::String(Cow::Borrowed(
                r#"
                <a href="index.html">Index</a>
                <a href="about.html">About</a>
                <a href="../up.html">About</a>
                <a href="/another.html">Another</a>
            "#,
            )),
            file_type_hint: Some(FileType::Html),
        };

        let inputs = HashSet::from_iter([input]);

        let links = collect(inputs, None, base).await.ok().unwrap();
        let links_str: HashSet<_> = links.iter().map(|x| x.url.as_str()).collect();

        let expected_links: HashSet<_> = HashSet::from_iter([
            ("file:///path/to/root/index.html"),
            ("file:///path/to/root/about.html"),
            ("file:///path/to/up.html"),
            ("file:///path/to/root/another.html"),
        ]);

        assert_eq!(links_str, expected_links);
    }
}
