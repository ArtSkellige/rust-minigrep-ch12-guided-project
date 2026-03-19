//! Core search logic for minigrep.
//! Provides case-sensitive and case-insensitive line matching against a query string.

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    // Lifetime 'a ties returned slices to `contents`, not `query`
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    // Shadowing `query` with an owned lowercase version
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        // Both sides lowercased so comparison is truly case-insensitive
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
Safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
