# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-inflector` and
`doctrine/inflector` 2.1.0. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | A `Pattern` or `Patterns` accepts every pattern that PCRE accepts, and compiles it at the first match. | `new()` compiles the pattern, and returns `PcreError::Unsupported` for one that the regex crate cannot translate. All built-in rules translate. | The Rust regex engine does not have every PCRE feature. | `vectors.rs::words_inflect_as_php` (all built-in rules) |
| 2 | An invalid pattern gives a warning at each match. It matches nothing, and a transformation returns `""`. | The same results, without a warning. | The port has no PHP warnings. | `vectors.rs::patterns_as_php` |
| 3 | `capitalize()` warns about an invalid range in its delimiters, such as `e..a`. `getFlippedSubstitutions()` warns when there are no substitutions. | The same results, without a warning. | The port has no PHP warnings. | `vectors.rs::capitalize_reads_ranges_as_php` |
| 4 | `build()` without a ruleset throws an `ArgumentCountError` that names the PHP file and line. | The same error, without the file and line. | There is no PHP file. | `vectors.rs::build_without_rules_is_an_argument_count_error` |
| 5 | `mb_strtolower()` uses the Unicode version of PHP. | It uses the Unicode version of Rust, which can be newer. Only letters that Unicode added later can differ. | The port uses the standard library. | `vectors.rs::strings_as_php` |
| 6 | `Ruleset` returns `Transformations`, `Patterns` and `Substitutions` objects. | It returns shared trait objects (`WordInflector`, `WordMatcher`). `getFlippedSubstitutions()` is thus only available on a `Substitutions` that the caller keeps. | The upstream tests replace these parts with mocks. | `rules_ruleset_test.rs` |
| 7 | A language factory extends the abstract `GenericLanguageInflectorFactory`. | A language factory contains one, and implements the `LanguageInflectorFactory` trait. | Rust has no class inheritance. | `inflector_factory_test.rs` |
| 8 | `createForLanguage()` and the constructors return the object. | They return a `Result`, because a pattern can fail to compile (No. 1). | See No. 1. | `inflector_factory_test.rs` |
