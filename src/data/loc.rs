use crate::language::{Language, LanguageType};
use std::cmp;
use std::collections::HashMap;
use std::path::Path;
use strum::IntoEnumIterator;

pub fn get_main_language(loc_by_language: &[(Language, usize)]) -> Option<Language> {
    loc_by_language.first().map(|(language, _)| *language)
}

/// Returns a vector of tuples containing all the languages detected inside the repository.
/// Each tuple is composed of the language and its corresponding loc (lines of code).
/// The vector is sorted by loc in descending order.
pub fn get_loc_by_language_sorted(
    dir: &Path,
    globs_to_exclude: &[String],
    language_types: &[LanguageType],
    include_hidden: bool,
) -> Option<Vec<(Language, usize)>> {
    let locs = get_locs(dir, globs_to_exclude, language_types, include_hidden);
    let loc_by_language_opt = get_loc_by_language(&locs);
    loc_by_language_opt.map(sort_by_loc)
}

fn sort_by_loc(map: HashMap<Language, usize>) -> Vec<(Language, usize)> {
    let mut vec: Vec<(Language, usize)> = map.into_iter().collect();
    vec.sort_by_key(|b| cmp::Reverse(b.1));
    vec
}

fn get_loc_by_language(languages: &tokei::Languages) -> Option<HashMap<Language, usize>> {
    let mut loc_by_language = HashMap::new();

    for (language_name, language) in languages {
        let loc = count_loc(language_name, language);

        if loc > 0 {
            *loc_by_language
                .entry(Language::from(*language_name))
                .or_insert(0) += loc;
        }
    }

    if loc_by_language.is_empty() {
        None
    } else {
        Some(loc_by_language)
    }
}

fn count_loc(language_type: &tokei::LanguageType, language: &tokei::Language) -> usize {
    count_loc_for_type(language_type, language.code, language.comments)
        + language
            .children
            .iter()
            .fold(0, |sum, (lang_type, reports)| {
                sum + reports.iter().fold(0, |sum, report| {
                    let stats = report.stats.summarise();
                    sum + count_loc_for_type(lang_type, stats.code, stats.comments)
                })
            })
}

fn count_loc_for_type(language_type: &tokei::LanguageType, code: usize, comments: usize) -> usize {
    match language_type {
        tokei::LanguageType::Markdown => code + comments,
        _ => code,
    }
}

fn get_locs(
    dir: &Path,
    globs_to_exclude: &[String],
    language_types: &[LanguageType],
    include_hidden: bool,
) -> tokei::Languages {
    let mut languages = tokei::Languages::new();
    let filtered_languages = filter_languages_on_type(language_types);

    let tokei_config = tokei::Config {
        types: Some(filtered_languages),
        hidden: Some(include_hidden),
        ..tokei::Config::default()
    };
    // An absolute path gives `anchor_glob` the prefix of every path tokei walks.
    let dir = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let globs_to_exclude: Vec<String> = globs_to_exclude
        .iter()
        .map(|glob| anchor_glob(glob, &dir))
        .collect();
    let ignored: Vec<&str> = globs_to_exclude.iter().map(AsRef::as_ref).collect();
    languages.get_statistics(&[&dir], &ignored, &tokei_config);
    languages
}

/// Makes a glob containing a path relative to `dir`: tokei would resolve it
/// from the current directory. As in `.gitignore`, a glob without a slash,
/// other than a trailing one, matches at any depth.
fn anchor_glob(glob: &str, dir: &Path) -> String {
    if !glob.trim_end_matches('/').contains('/') {
        return glob.to_string();
    }
    // Write `dir` as a glob: separators become `/` and glob characters are escaped.
    let mut root = String::new();
    for chunk in dir.as_os_str().as_encoded_bytes().utf8_chunks() {
        for c in chunk.valid().chars() {
            if std::path::is_separator(c) {
                root.push('/');
            } else {
                if "*?[]{}\\".contains(c) {
                    root.push('\\');
                }
                root.push(c);
            }
        }
        // tokei only takes globs as `&str`, so a byte that is not valid UTF-8
        // becomes `?`, which matches any single byte.
        root.extend(chunk.invalid().iter().map(|_| '?'));
    }
    // Only the first slash marks the glob as anchored, the root keeps its own.
    format!(
        "/{}/{}",
        root.trim_end_matches('/'),
        glob.trim_start_matches('/')
    )
}

fn filter_languages_on_type(types: &[LanguageType]) -> Vec<tokei::LanguageType> {
    Language::iter()
        .filter(|language| types.contains(&language.language_type()))
        .flat_map(|language| language.tokei_types().iter().copied())
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use tokei;

    #[test]
    fn get_loc_by_language_counts_md_comments() {
        let js = tokei::Language {
            blanks: 25,
            comments: 50,
            code: 100,
            ..Default::default()
        };
        let js_type = tokei::LanguageType::JavaScript;

        let md = tokei::Language {
            blanks: 50,
            comments: 200,
            code: 100,
            ..Default::default()
        };
        let md_type = tokei::LanguageType::Markdown;

        let mut languages = tokei::Languages::new();
        languages.insert(js_type, js);
        languages.insert(md_type, md);

        let loc_by_language = get_loc_by_language(&languages).unwrap();

        // NOTE: JS  with 100 lines of code, MD with 300 lines of code + comments
        assert_eq!(loc_by_language[&Language::JavaScript], 100);
        assert_eq!(loc_by_language[&Language::Markdown], 300);
    }

    #[test]
    fn deeply_nested_total_loc() {
        let mut bash_code_stats = tokei::CodeStats::new();
        // NOTE: When inside Markdown, comments should be counted as code
        bash_code_stats.code = 5;
        bash_code_stats.blanks = 1;
        bash_code_stats.comments = 2;

        let mut md_code_stats = tokei::CodeStats::new();
        md_code_stats.code = 10;
        md_code_stats.blanks = 2;
        md_code_stats.comments = 4;
        md_code_stats
            .blobs
            .insert(tokei::LanguageType::Bash, bash_code_stats);
        // NOTE: This may break if tokei ever does more than just assign `name` to a field
        let mut md_report = tokei::Report::new("/tmp/file.ipynb".into());
        md_report.stats = md_code_stats;

        let mut jupyter_notebook = tokei::Language::default();
        jupyter_notebook
            .children
            .insert(tokei::LanguageType::Markdown, vec![md_report]);

        let mut languages = tokei::Languages::new();
        languages.insert(tokei::LanguageType::Jupyter, jupyter_notebook);

        let loc_by_language = get_loc_by_language(&languages).unwrap();

        assert_eq!(loc_by_language[&Language::Jupyter], 21);
    }

    // https://github.com/o2sh/onefetch/issues/966
    #[test]
    fn get_loc_by_language_should_not_panic_when_children_language_is_not_supported() {
        let mut stylus_code_stats = tokei::CodeStats::new();
        stylus_code_stats.code = 10;
        stylus_code_stats.blanks = 2;
        stylus_code_stats.comments = 4;

        let mut stylus_report = tokei::Report::new("/tmp/file.vue".into());
        stylus_report.stats = stylus_code_stats;

        let mut vue = tokei::Language {
            blanks: 50,
            comments: 200,
            code: 100,
            ..Default::default()
        };

        vue.children
            .insert(tokei::LanguageType::Stylus, vec![stylus_report]);

        let mut languages = tokei::Languages::new();
        languages.insert(tokei::LanguageType::Vue, vue);

        let loc_by_language = get_loc_by_language(&languages).unwrap();

        assert_eq!(loc_by_language[&Language::Vue], 110);
    }

    #[test]
    fn test_get_loc_by_language_sorted() {
        let mut map = HashMap::new();
        map.insert(Language::Ada, 300);
        map.insert(Language::Java, 40);
        map.insert(Language::Rust, 1200);
        map.insert(Language::Go, 8);

        let sorted_map = sort_by_loc(map);

        let expected_order = vec![
            (Language::Rust, 1200),
            (Language::Ada, 300),
            (Language::Java, 40),
            (Language::Go, 8),
        ];
        let actual_order: Vec<_> = sorted_map.into_iter().collect();

        assert_eq!(expected_order, actual_order);
    }

    #[test]
    fn cpp_headers_and_modules_are_counted_as_cpp() {
        let mut languages = tokei::Languages::new();
        for (language_type, code) in [
            (tokei::LanguageType::Cpp, 100),
            (tokei::LanguageType::CppHeader, 40),
            (tokei::LanguageType::CppModule, 25),
        ] {
            languages.insert(
                language_type,
                tokei::Language {
                    code,
                    ..Default::default()
                },
            );
        }

        let loc_by_language = get_loc_by_language(&languages).unwrap();

        assert_eq!(loc_by_language.len(), 1);
        assert_eq!(loc_by_language[&Language::Cpp], 165);
    }

    #[test]
    fn programming_filter_includes_cpp_aliases() {
        let tokei_types = filter_languages_on_type(&[LanguageType::Programming]);

        assert!(tokei_types.contains(&tokei::LanguageType::Cpp));
        assert!(tokei_types.contains(&tokei::LanguageType::CppHeader));
        assert!(tokei_types.contains(&tokei::LanguageType::CppModule));
    }

    #[test]
    fn excluded_paths_are_relative_to_the_scanned_directory() {
        let loc = |dir: &Path, glob: &str| -> usize {
            get_loc_by_language_sorted(dir, &[glob.into()], &[LanguageType::Programming], false)
                .unwrap()
                .iter()
                .map(|(_, loc)| loc)
                .sum()
        };
        let absolute = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

        for dir in [Path::new("src"), &absolute] {
            let without_images = loc(dir, "image");
            assert!(without_images < loc(dir, "no-such-file"));
            assert_eq!(loc(dir, "render/image"), without_images);
            assert_eq!(loc(dir, "/render/image/"), without_images);
            assert_eq!(loc(dir, "render/image/*.rs"), without_images);
            // Not at the root of the scanned directory.
            assert_eq!(loc(dir, "/image"), loc(dir, "no-such-file"));
        }
    }

    #[test]
    fn anchor_glob_escapes_the_directory() {
        let dir = Path::new("/home/me/[old] app");

        assert_eq!(
            anchor_glob("src/*.rs", dir),
            "//home/me/\\[old\\] app/src/*.rs"
        );
        assert_eq!(anchor_glob("vendor/", dir), "vendor/");
    }

    #[cfg(unix)]
    #[test]
    fn anchor_glob_keeps_the_length_of_a_directory_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let dir = Path::new(std::ffi::OsStr::from_bytes(b"/home/Jos\xe9\xff/app"));

        assert_eq!(anchor_glob("src/gen", dir), "//home/Jos??/app/src/gen");
    }

    #[test]
    fn cpp_aliases_are_not_scanned_when_cpp_is_filtered_out() {
        let tokei_types = filter_languages_on_type(&[LanguageType::Markup]);

        assert!(!tokei_types.contains(&tokei::LanguageType::CppHeader));
        assert!(!tokei_types.contains(&tokei::LanguageType::CppModule));
    }
}
