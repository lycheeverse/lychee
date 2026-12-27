# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.24.2...lychee-v0.25.0) - 2026-12-27

### Added

- *(config)* support per-host accept status codes ([#2223](https://github.com/lycheeverse/lychee/pull/2223))
- add --cache-location to configure the request cache path ([#2285](https://github.com/lycheeverse/lychee/pull/2285))
- add --cache-location to configure the request cache path
- match github's markdown fragment generation ([#2153](https://github.com/lycheeverse/lychee/pull/2153))
- list ignored (IGNORED) links in the run summary ([#2243](https://github.com/lycheeverse/lychee/pull/2243))

### Fixed

- retry rejected transient HTTP status codes ([#2324](https://github.com/lycheeverse/lychee/pull/2324))
- append fallback extensions past a pre-existing extension
- default-extension not applied to local files, and tweak help ([#2245](https://github.com/lycheeverse/lychee/pull/2245))
- count network errors in per-host statistics ([#2203](https://github.com/lycheeverse/lychee/pull/2203))
- hide "cannot send response to queue: SendError" message ([#2209](https://github.com/lycheeverse/lychee/pull/2209))

### Other

- Better http2 error message ([#2374](https://github.com/lycheeverse/lychee/pull/2374))
- Address clippy lints ([#2382](https://github.com/lycheeverse/lychee/pull/2382))
- Fix issues after dependency update
- *(deps)* bump the dependencies group across 1 directory with 18 updates
- Honor --format when dumping links ([#2339](https://github.com/lycheeverse/lychee/pull/2339))
- sort dependencies in Cargo.toml files ([#2330](https://github.com/lycheeverse/lychee/pull/2330))
- *(deps)* bump the dependencies group with 6 updates
- Use live github API to test markdown heading fragments ([#2265](https://github.com/lycheeverse/lychee/pull/2265))
- Leave emoji out of the stats summary in plain mode ([#2311](https://github.com/lycheeverse/lychee/pull/2311))
- fix outdated versions, file formats and test-utils MSRV ([#2329](https://github.com/lycheeverse/lychee/pull/2329))
- bump MSRV to Rust 1.89 for dependency updates ([#2328](https://github.com/lycheeverse/lychee/pull/2328))
- *(deps)* bump the dependencies group across 1 directory with 8 updates
- Auto-generate JSON schema from Rust types ([#2299](https://github.com/lycheeverse/lychee/pull/2299))
- Fix duplicate JUnit test names for repeated links ([#2304](https://github.com/lycheeverse/lychee/pull/2304))
- Reject cached responses with invalid status codes
- Remove unnecessary comment annotations and emphasis markup
- Reevaluate cached status codes and simplify host accept lookup
- *(config)* cover per-host accept on checker, merge, and cache-key host ([#2223](https://github.com/lycheeverse/lychee/pull/2223))
- *(deps)* bump the dependencies group across 1 directory with 11 updates
- Merge pull request #2294 from lycheeverse/fix/local-large-file-test
- Merge pull request #2250 from sjh9714/fix-myst-block-heading-anchors
- Align Markdown attribute parsing with MyST behavior
- Handle MyST heading attributes
- Fix Markdown fragment attribute parsing
- replace flaky large file URLs
- add --cache-location to README usage section
- Extend --include-fragments docu #2278 ([#2281](https://github.com/lycheeverse/lychee/pull/2281))
- Add MegaLinter to users list ([#2277](https://github.com/lycheeverse/lychee/pull/2277))
- *(deps)* bump dependencies and fix rustls feature flag  ([#2269](https://github.com/lycheeverse/lychee/pull/2269))
- add missing `cfg(test)` and fix new 1.97 warnings ([#2266](https://github.com/lycheeverse/lychee/pull/2266))
- Add short per-domain statistics ([#2253](https://github.com/lycheeverse/lychee/pull/2253))
- Add domains and links to the Per-host stats header ([#2252](https://github.com/lycheeverse/lychee/pull/2252))
- Append fallback extensions when the pre-existing extension has a space ([#2236](https://github.com/lycheeverse/lychee/pull/2236))
- address block heading anchor review
- add generic Cache to deduplicate in-progress tasks ([#2188](https://github.com/lycheeverse/lychee/pull/2188))
- pipeline flow in `check.rs` (streams and fewer queues) ([#2136](https://github.com/lycheeverse/lychee/pull/2136))
- Fix broken links ([#2227](https://github.com/lycheeverse/lychee/pull/2227))
- Fix/rustdoc warnings#2045 ([#2084](https://github.com/lycheeverse/lychee/pull/2084))
- *(deps)* bump the dependencies group with 5 updates
- Replace Wayback Availability API with direct snapshot URLs ([#2167](https://github.com/lycheeverse/lychee/pull/2167))
- Add binstall in docs ([#2222](https://github.com/lycheeverse/lychee/pull/2222))
- Support HTTP request method fallback ([#2218](https://github.com/lycheeverse/lychee/pull/2218))
- Make `lychee::latest` track the latest stable release, add `nightly` tag ([#2219](https://github.com/lycheeverse/lychee/pull/2219))
- Treat .qmd and .Rmd files as Markdown ([#2172](https://github.com/lycheeverse/lychee/pull/2172))
- Replace custom rate limit header parsing with rate-limits crate ([#2135](https://github.com/lycheeverse/lychee/pull/2135))
- remove broken GitHub Action TOC link in README ([#2216](https://github.com/lycheeverse/lychee/pull/2216))
- Remove deprecated flags from codebase. ([#2208](https://github.com/lycheeverse/lychee/pull/2208))
- tweaks features table in readme ([#2171](https://github.com/lycheeverse/lychee/pull/2171))
- Use hints for root-relative links error ([#2197](https://github.com/lycheeverse/lychee/pull/2197))
- Merge pull request #2207 from lycheeverse/dependabot/cargo/dependencies-db312993ac
- Credit NLnet ([#2200](https://github.com/lycheeverse/lychee/pull/2200))
- *(deps)* bump the dependencies group with 4 updates
- *(deps)* bump the dependencies group across 1 directory with 7 updates
- move basic auth credentials out of Request  ([#2164](https://github.com/lycheeverse/lychee/pull/2164))
- *(deps)* bump the dependencies group with 2 updates
- Update changelogs for v0.24.2 ([#2180](https://github.com/lycheeverse/lychee/pull/2180))

## [0.24.2](https://github.com/lycheeverse/lychee/compare/lychee-v0.24.1...lychee-v0.24.2) - 2026-04-30

### Added

- User hints ([#2021](https://github.com/lycheeverse/lychee/pull/2021))
- Publish on PyPI ([#1931](https://github.com/lycheeverse/lychee/pull/1931))

### Fixed

- Typo in README.md ([#2173](https://github.com/lycheeverse/lychee/pull/2173))
- Update binstall metadata after 0.24.0 restructure ([#2165](https://github.com/lycheeverse/lychee/pull/2165))

### Other

- *(deps)* bump the dependencies group with 8 updates
- Update all container images to debian trixie ([#2177](https://github.com/lycheeverse/lychee/pull/2177))

## [0.24.1](https://github.com/lycheeverse/lychee/compare/lychee-v0.24.0...lychee-v0.24.1) - 2026-04-24

### Other

- Update changelogs

## [0.24.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.23.0...lychee-v0.24.0) - 2026-04-24

### Added

- Check text fragments ([#2138](https://github.com/lycheeverse/lychee/pull/2138))
- Allow bool flag merging ([#2137](https://github.com/lycheeverse/lychee/pull/2137))
- Show redirects & remaps ([#2094](https://github.com/lycheeverse/lychee/pull/2094))
- Hide progress bar if input is `stdin` only ([#1938](https://github.com/lycheeverse/lychee/pull/1938))
- Support sitemap.xml ([#2071](https://github.com/lycheeverse/lychee/pull/2071))
- Allow accepting timeouts ([#2063](https://github.com/lycheeverse/lychee/pull/2063))
- Support multiple config files ([#2007](https://github.com/lycheeverse/lychee/pull/2007))
- Show line & column numbers ([#2056](https://github.com/lycheeverse/lychee/pull/2056))
- Add JUnit format ([#2066](https://github.com/lycheeverse/lychee/pull/2066))
- Respect HTTP error codes in CLI inputs ([#2101](https://github.com/lycheeverse/lychee/pull/2101))
- Add shell completions for lychee ([#1972](https://github.com/lycheeverse/lychee/pull/1972))
- Document file format support ([#2052](https://github.com/lycheeverse/lychee/pull/2052))
- Increase value for --max-redirects ([#2087](https://github.com/lycheeverse/lychee/pull/2087))

### Fixed

- Prevent 0 value for max-concurrency and threads ([#2145](https://github.com/lycheeverse/lychee/pull/2145))
- Use the remapped URI for the cache key ([#1818](https://github.com/lycheeverse/lychee/issues/1818)) ([#2109](https://github.com/lycheeverse/lychee/pull/2109))
- *(cli)* bump open files limit on macOS and Linux ([#2106](https://github.com/lycheeverse/lychee/pull/2106))
- Fix matching logic for glob hidden files ([#2130](https://github.com/lycheeverse/lychee/pull/2130))
- Fix output path not validated before the run ([#2148](https://github.com/lycheeverse/lychee/pull/2148))
- Fix double count ([#2088](https://github.com/lycheeverse/lychee/pull/2088))
- Prevent duplicate requests to the same URLs ([#2067](https://github.com/lycheeverse/lychee/pull/2067))
- Fix Windows Absolute Path Parsing and Remove HTTP Assumption ([#1837](https://github.com/lycheeverse/lychee/pull/1837))

### Other

- Make website checker return Status always, rather than Result ([#2140](https://github.com/lycheeverse/lychee/pull/2140))
- Remove the `Redirect` and `Remapped` wrapper variants from the `Status` enum. ([#2129](https://github.com/lycheeverse/lychee/pull/2129))
- Allow root-dir that doesn't exist ([#2127](https://github.com/lycheeverse/lychee/pull/2127))
- Unify input URL fetching with the link-checker's HostPool ([#2100](https://github.com/lycheeverse/lychee/pull/2100))
- Unify Releases Across Operating Systems ([#1957](https://github.com/lycheeverse/lychee/pull/1957))
- Remove raw mode ([#2086](https://github.com/lycheeverse/lychee/pull/2086))
- Always show full config parse errors with full details in output ([#2149](https://github.com/lycheeverse/lychee/pull/2149))
- Add tests for the current state of "Checking a Local Folder with URL Remapping" ([#1965](https://github.com/lycheeverse/lychee/pull/1965))
- Move caching logic to cache ([#2123](https://github.com/lycheeverse/lychee/pull/2123))
- Support multiple config file formats and refactor config module ([#2104](https://github.com/lycheeverse/lychee/pull/2104))
- Never cache errors on disk
- Report input source errors rather than tokio panics ([#2074](https://github.com/lycheeverse/lychee/pull/2074))
- Add WaitGroup for waiting for a dynamic set of tasks  ([#2046](https://github.com/lycheeverse/lychee/pull/2046))
- [**breaking**] add BaseInfo for resolving links, delete Base, cleanup utils ([#2005](https://github.com/lycheeverse/lychee/pull/2005))

## [0.23.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.22.0...lychee-v0.23.0) - 2026-02-13

### Added

- Implement per-host rate limiting and statistics ([#1929](https://github.com/lycheeverse/lychee/pull/1929))
- Per-host caching ([#1974](https://github.com/lycheeverse/lychee/pull/1974))
- Replace OpenSSL with rustls  ([#1928](https://github.com/lycheeverse/lychee/pull/1928))
- Replace check-if-email-exists with mailify ([#1985](https://github.com/lycheeverse/lychee/pull/1985))
- Redirect hint ([#2020](https://github.com/lycheeverse/lychee/pull/2020))
- Extract URLs from CSS ([#1956](https://github.com/lycheeverse/lychee/pull/1956))
- Improve wikilink parsing and checking ([#1799](https://github.com/lycheeverse/lychee/pull/1799))

### Fixed

- CacheableResponse should only download file when needed ([#2035](https://github.com/lycheeverse/lychee/pull/2035))
- Combine host stats with response stats ([#1975](https://github.com/lycheeverse/lychee/pull/1975))
- Use u8 instead of i8 for log level values
- Accept ranges ([#1989](https://github.com/lycheeverse/lychee/pull/1989))
- Rejected urls ([#1990](https://github.com/lycheeverse/lychee/pull/1990))

### Other

- Speed up slow tests ([#2019](https://github.com/lycheeverse/lychee/pull/2019))
- Improve README.md UX ([#2029](https://github.com/lycheeverse/lychee/pull/2029))
- Update to reqwest 0.13.1 & cargo update
- Use absolute instead of canonicalize for relative root-dir ([#2008](https://github.com/lycheeverse/lychee/pull/2008))
- Log successful responses only for Debug and Trace
- Only show redirect details in verbose mode
- Show status code in redirect list
- Update comparison table ([#1997](https://github.com/lycheeverse/lychee/pull/1997))
- Specify that Scoop installation is for Windows ([#1969](https://github.com/lycheeverse/lychee/pull/1969))
- Extract record_cache_event & skip mail caching
- Add tldr-pages link to README ([#1963](https://github.com/lycheeverse/lychee/pull/1963))
- *(deps)* bump the dependencies group across 1 directory with 3 updates ([#1961](https://github.com/lycheeverse/lychee/pull/1961))
- *(deps)* bump the dependencies group with 2 updates
- *(deps)* bump the dependencies group across 1 directory with 4 updates
- *(deps)* bump the dependencies group with 5 updates ([#1988](https://github.com/lycheeverse/lychee/pull/1988))
- *(deps)* bump the dependencies group with 4 updates ([#1978](https://github.com/lycheeverse/lychee/pull/1978))
- *(deps)* bump the dependencies group with 4 updates ([#1973](https://github.com/lycheeverse/lychee/pull/1973))

## [0.22.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.21.0...lychee-v0.22.0) - 2025-12-05

### Added

- Support relative --root-dir ([#1912](https://github.com/lycheeverse/lychee/pull/1912))
- Propagate input loading/collecting errors to top level  ([#1864](https://github.com/lycheeverse/lychee/pull/1864))
- File preprocessing ([#1891](https://github.com/lycheeverse/lychee/pull/1891))

### Fixed

- Make file matcher respect the hidden option ([#1936](https://github.com/lycheeverse/lychee/pull/1936))
- Inverted gitignore behaviour for --dump-inputs  ([#1882](https://github.com/lycheeverse/lychee/pull/1882))

### Other

- *(deps)* bump the dependencies group with 5 updates ([#1944](https://github.com/lycheeverse/lychee/pull/1944))
- Progress bar ([#1914](https://github.com/lycheeverse/lychee/pull/1914))
- Bump the dependencies group with 3 updates ([#1933](https://github.com/lycheeverse/lychee/pull/1933))
- Fix parsing larger HTML blocks in MDX files ([#1924](https://github.com/lycheeverse/lychee/pull/1924))
- Use markdown formatting for files-from help text ([#1917](https://github.com/lycheeverse/lychee/pull/1917))
- Bump the dependencies group across 1 directory with 8 updates ([#1916](https://github.com/lycheeverse/lychee/pull/1916))
- Use log::Level's deserialiser, and link example TOML ([#1907](https://github.com/lycheeverse/lychee/pull/1907))
- Config file up to date ([#1906](https://github.com/lycheeverse/lychee/pull/1906))
- Check glob validity when parsing input source arguments ([#1869](https://github.com/lycheeverse/lychee/pull/1869))
- Fix typos, and configure the typos tool ([#1895](https://github.com/lycheeverse/lychee/pull/1895))
- Address new clippy lints with version 1.91
- Bump MSRV
- Bump the dependencies group across 1 directory with 7 updates

## [0.21.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.20.1...lychee-v0.21.0) - 2025-10-23

### Added

- print warning if input source matches no files ([#1865](https://github.com/lycheeverse/lychee/pull/1865))
- *(base-url)* [**breaking**] disallow relative local base to avoid confusion ([#1857](https://github.com/lycheeverse/lychee/pull/1857))
- improve InvalidIndexFile error to mention index file names ([#1859](https://github.com/lycheeverse/lychee/pull/1859))

### Fixed

- move log level padding outside brackets ([#1871](https://github.com/lycheeverse/lychee/pull/1871))
- do not reuse excluded status from cache ([#1850](https://github.com/lycheeverse/lychee/pull/1850))
- fields missing from config.toml parsing logic ([#1843](https://github.com/lycheeverse/lychee/pull/1843))

### Other

- Bump the dependencies group across 1 directory with 15 updates ([#1874](https://github.com/lycheeverse/lychee/pull/1874))
- Inline formatting arguments for anyhow macros as per new lint
- Man pages ([#1858](https://github.com/lycheeverse/lychee/pull/1858))
- Add --default-extension argument to force file format ([#1842](https://github.com/lycheeverse/lychee/pull/1842))
- Hard wrap help text for options ([#1854](https://github.com/lycheeverse/lychee/pull/1854))
- Bump the dependencies group with 6 updates ([#1855](https://github.com/lycheeverse/lychee/pull/1855))
- Add exhaustivity check for `fold_in!` macro ([#1848](https://github.com/lycheeverse/lychee/pull/1848))
- Additional redirect reporting ([#1853](https://github.com/lycheeverse/lychee/pull/1853))
- Redirect reporting ([#1725](https://github.com/lycheeverse/lychee/pull/1725))
- Add WinGet installation instructions ([#1849](https://github.com/lycheeverse/lychee/pull/1849))
- [**breaking**] Use `ResolvedInputSource` downstream of `InputContent` ([#1840](https://github.com/lycheeverse/lychee/pull/1840))
- Bump the dependencies group with 5 updates ([#1845](https://github.com/lycheeverse/lychee/pull/1845))
- Implement `--files-from` Option ([#1836](https://github.com/lycheeverse/lychee/pull/1836))
- Apply fallback extensions if directory links resolve to a dir ([#1826](https://github.com/lycheeverse/lychee/pull/1826))
- Clarify `--base-url` and `--root-dir` and their interactions ([#1787](https://github.com/lycheeverse/lychee/pull/1787))
- Add test for making sure URL inputs always get checked ([#1824](https://github.com/lycheeverse/lychee/pull/1824))
- Add conda install to readme ([#1822](https://github.com/lycheeverse/lychee/pull/1822))
- Bump the dependencies group with 3 updates ([#1821](https://github.com/lycheeverse/lychee/pull/1821))
- Refactor error reporting ([#1731](https://github.com/lycheeverse/lychee/pull/1731))

## [0.20.1](https://github.com/lycheeverse/lychee/compare/lychee-v0.20.0...lychee-v0.20.1) - 2025-08-25

### Other

- Always check files explicitly if specified by user or matched by user glob ([#1816](https://github.com/lycheeverse/lychee/pull/1816))
- *(docs)* update TOC
- Bump the dependencies group across 1 directory with 3 updates ([#1812](https://github.com/lycheeverse/lychee/pull/1812))
- Update changelog

## [0.20.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.19.1...lychee-v0.20.0) - 2025-08-21

### Added

- make wikilink extraction and checking opt-in ([#1803](https://github.com/lycheeverse/lychee/pull/1803))
- skip fragment checking for unsupported MIME types ([#1744](https://github.com/lycheeverse/lychee/pull/1744))
- add 'user-content-' prefix to support github markdown fragment ([#1750](https://github.com/lycheeverse/lychee/pull/1750))

### Fixed

- do not check the fragment when http response err but accepted ([#1763](https://github.com/lycheeverse/lychee/pull/1763))
- treat a fragment in an empty directory as an error ([#1756](https://github.com/lycheeverse/lychee/pull/1756))
- resolve index file inside a directory ([#1752](https://github.com/lycheeverse/lychee/pull/1752))
- skip fragment check if website URL doesn't contain fragment ([#1733](https://github.com/lycheeverse/lychee/pull/1733))

### Other

- Bump dependencies ([#1811](https://github.com/lycheeverse/lychee/pull/1811))
- Skip binary and invalid UTF-8 inputs ([#1810](https://github.com/lycheeverse/lychee/pull/1810))
- Refactor input dumping and path retrieval with extension filtering ([#1648](https://github.com/lycheeverse/lychee/pull/1648))
- Use a HashSet to store inputs and avoid duplicates ([#1781](https://github.com/lycheeverse/lychee/pull/1781))
- add `--index-files` flag, and turn off index file checking by default ([#1777](https://github.com/lycheeverse/lychee/pull/1777))
- Cleanup input example ([#1792](https://github.com/lycheeverse/lychee/pull/1792))
- Fix missing identifier in snap build action; add snap install to readme ([#1793](https://github.com/lycheeverse/lychee/pull/1793))
- refactor `test_fragments` to clarify expected successes/fails ([#1776](https://github.com/lycheeverse/lychee/pull/1776))
- Regular expressions for exclude_path ([#1766](https://github.com/lycheeverse/lychee/pull/1766))
- Replace unmaintained human-sort with numeric-sort ([#1759](https://github.com/lycheeverse/lychee/pull/1759))
- Fix basic auth ([#1748](https://github.com/lycheeverse/lychee/pull/1748))
- Update 'Users' section in the README
- Add ProseKit to users
- Migrate to Clippy 1.88 ([#1749](https://github.com/lycheeverse/lychee/pull/1749))
- fix assertion in fragment checks
- Replace unreliable API URL
- display unsupported URLs ([#1727](https://github.com/lycheeverse/lychee/pull/1727))

## [0.19.1](https://github.com/lycheeverse/lychee/compare/lychee-v0.19.0...lychee-v0.19.1) - 2025-06-16

### Other

- Don't echo potentially sensitive header data ([#1728](https://github.com/lycheeverse/lychee/pull/1728))
- Update changelog

## [0.19.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.18.1...lychee-v0.19.0) - 2025-06-11

Most notably with this release the deprecated `--exclude-mail` flag was removed and the behavior of the `--accept` flag was updated. Previously, status codes such as `200 OK` were always accepted. Now they are only accepted by default. This means providing the argument `--accept 201` now rejects status code `200 OK`.

### Added

- Raise error when the default config file is invalid ([#1715](https://github.com/lycheeverse/lychee/pull/1715))
- Detect website fragments ([#1675](https://github.com/lycheeverse/lychee/pull/1675))
- Move archive functionality to library ([#1720](https://github.com/lycheeverse/lychee/pull/1720))
- Add TLS version option ([#1655](https://github.com/lycheeverse/lychee/pull/1655))
- Add FreeBSD-Ask to users ([#1662](https://github.com/lycheeverse/lychee/pull/1662))
- Add support for custom file extensions in link checking. ([#1559](https://github.com/lycheeverse/lychee/pull/1559))
- Add support for custom headers in input processing ([#1561](https://github.com/lycheeverse/lychee/pull/1561))
- Add possible values for minimum TLS version in help message ([#1693](https://github.com/lycheeverse/lychee/pull/1693))

### Fixed

- Only check fragments inside files ([#1713](https://github.com/lycheeverse/lychee/pull/1713))
- Update --accept behaviour (https://github.com/lycheeverse/lychee/issues/1661)
- Allow header values that contain equal signs ([#1647](https://github.com/lycheeverse/lychee/pull/1647))

### Other

- Remove deprecated `--exclude-mail` flag ([#1669](https://github.com/lycheeverse/lychee/issues/1669))
- Bump the dependencies group across 1 directory with 3 updates ([#1714](https://github.com/lycheeverse/lychee/pull/1714))
- Upgrade to 2024 edition ([#1711](https://github.com/lycheeverse/lychee/pull/1711))
- Fix `test_exclude_example_domains` ([#1712](https://github.com/lycheeverse/lychee/pull/1712))
- Fix lints ([#1705](https://github.com/lycheeverse/lychee/pull/1705))
- Bump the dependencies group with 2 updates
- Bump the dependencies group across 1 directory with 11 updates ([#1692](https://github.com/lycheeverse/lychee/pull/1692))
- Specify MSRV ([#1676](https://github.com/lycheeverse/lychee/pull/1676))
- Make clippy happy ([#1681](https://github.com/lycheeverse/lychee/pull/1681))
- Bump the dependencies group with 3 updates ([#1670](https://github.com/lycheeverse/lychee/pull/1670))
- Fix accept/exclude range syntax and docs ([#1668](https://github.com/lycheeverse/lychee/pull/1668))
- Bump the dependencies group with 4 updates ([#1664](https://github.com/lycheeverse/lychee/pull/1664))
- Bump the dependencies group with 11 updates ([#1656](https://github.com/lycheeverse/lychee/pull/1656))
- Bump the dependencies group across 1 directory with 14 updates ([#1653](https://github.com/lycheeverse/lychee/pull/1653))
- Format Markdown URLs with `<>` instead of `[]()` ([#1638](https://github.com/lycheeverse/lychee/pull/1638))
- Bump the dependencies group across 1 directory with 21 updates ([#1643](https://github.com/lycheeverse/lychee/pull/1643))
- Add tests for URL extraction ending with a period ([#1641](https://github.com/lycheeverse/lychee/pull/1641))
- Renamed `base` to `base_url` (fixes #1607) ([#1629](https://github.com/lycheeverse/lychee/pull/1629))

## [0.18.1](https://github.com/lycheeverse/lychee/compare/lychee-v0.18.0...lychee-v0.18.1) - 2025-02-06

### Fixed

- do not fail on empty # and #top fragments (#1609)

### Other

- Fix Porgressbar rendering Checkbox (Fixes [#1626](https://github.com/lycheeverse/lychee/issues/1626)) ([#1627](https://github.com/lycheeverse/lychee/pull/1627))
- Add Checkbox Formatting Option for Markdown Reports ([#1623](https://github.com/lycheeverse/lychee/pull/1623))
- Fix new clippy lints ([#1625](https://github.com/lycheeverse/lychee/pull/1625))
- Bump the dependencies group with 3 updates ([#1604](https://github.com/lycheeverse/lychee/pull/1604))
- Bump the dependencies group with 3 updates ([#1602](https://github.com/lycheeverse/lychee/pull/1602))
- Bump the dependencies group with 6 updates ([#1597](https://github.com/lycheeverse/lychee/pull/1597))

## [0.18.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.17.0...lychee-v0.18.0) - 2024-12-18

### Other

- Bump the dependencies group across 1 directory with 11 updates ([#1589](https://github.com/lycheeverse/lychee/pull/1589))
- Introduce --root-dir ([#1576](https://github.com/lycheeverse/lychee/pull/1576))
- Fix retries ([#1573](https://github.com/lycheeverse/lychee/pull/1573))
- Pass along --max-retries config option ([#1572](https://github.com/lycheeverse/lychee/pull/1572))
- Bump the dependencies group with 4 updates ([#1571](https://github.com/lycheeverse/lychee/pull/1571))
- Bump the dependencies group with 4 updates ([#1570](https://github.com/lycheeverse/lychee/pull/1570))
- Bump the dependencies group with 4 updates ([#1566](https://github.com/lycheeverse/lychee/pull/1566))
- Rename `fail_map` to `error_map` for improved clarity in response statistics ([#1560](https://github.com/lycheeverse/lychee/pull/1560))
- Add quirks support for `youtube-nocookie.com` and youtube embed URLs ([#1563](https://github.com/lycheeverse/lychee/pull/1563))
- Support excluded paths in `--dump-inputs` ([#1556](https://github.com/lycheeverse/lychee/pull/1556))
- Improve robustness of cache integration test ([#1557](https://github.com/lycheeverse/lychee/pull/1557))
- Bump the dependencies group across 1 directory with 7 updates ([#1552](https://github.com/lycheeverse/lychee/pull/1552))
- Bring back error output for links (#1553)

## [0.17.0](https://github.com/lycheeverse/lychee/compare/lychee-v0.16.1...lychee-v0.17.0) - 2024-11-06

### Fixed

- Remove tokio console subscriber ([#1524](https://github.com/lycheeverse/lychee/pull/1524))

### Other

- Bump the dependencies group across 1 directory with 12 updates ([#1544](https://github.com/lycheeverse/lychee/pull/1544))
- Ignore casing when processing markdown fragments + check for percent encoded ancors ([#1535](https://github.com/lycheeverse/lychee/pull/1535))
- Refactor cache handling test to make it more robust ([#1548](https://github.com/lycheeverse/lychee/pull/1548))
- Fix format option in configuration file ([#1547](https://github.com/lycheeverse/lychee/pull/1547))
- Fix skipping of email addresses in stylesheets ([#1546](https://github.com/lycheeverse/lychee/pull/1546))
- Add support for relative links ([#1489](https://github.com/lycheeverse/lychee/pull/1489))
- Update `pkg-url` of cargo binstall ([#1532](https://github.com/lycheeverse/lychee/pull/1532))
- Bump the dependencies group with 3 updates ([#1530](https://github.com/lycheeverse/lychee/pull/1530))
- Allow excluding cache based on status code ([#1403](https://github.com/lycheeverse/lychee/pull/1403))
- Respect timeout when retrieving archived link ([#1526](https://github.com/lycheeverse/lychee/pull/1526))
- Disable Wayback machine tests
- Bump the dependencies group with 6 updates ([#1516](https://github.com/lycheeverse/lychee/pull/1516))
