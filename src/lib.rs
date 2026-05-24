//! # Name of Person
//!
//! A Rust library for parsing and formatting personal names in various forms.
//! This is a port of the [Basecamp name_of_person gem](https://github.com/basecamp/name_of_person).
//!
//! ## Example
//!
//! ```rust
//! use name_of_person::PersonName;
//!
//! let person = PersonName::parse("David Heinemeier Hansson").unwrap();
//! assert_eq!(person.first(), "David");
//! assert_eq!(person.familiar(), "David H.");
//! assert_eq!(person.initials(), "DHH");
//! ```

use regex::Regex;
use std::fmt;

/// Represents the different format options for a person's name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonNameForm {
    /// Full name (e.g., "David Heinemeier Hansson")
    Full,
    /// First name only (e.g., "David")
    First,
    /// Last name only (e.g., "Heinemeier Hansson")
    Last,
    /// First name + last initial (e.g., "David H.")
    Familiar,
    /// First initial + last name (e.g., "D. Heinemeier Hansson")
    Abbreviated,
    /// Last name first for sorting (e.g., "Heinemeier Hansson, David")
    Sorted,
    /// Name initials (e.g., "DHH")
    Initials,
}

/// A parsed representation of a person's name
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonName {
    first: String,
    last: Option<String>,
    full_name: String,
}

impl PersonName {
    /// Creates a new `PersonName` with the given first and last names.
    ///
    /// # Arguments
    ///
    /// * `first` - The first name (required, must be non-empty)
    /// * `last` - The last name (optional)
    ///
    /// # Errors
    ///
    /// Returns an error if `first` is empty.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.first(), "David");
    /// ```
    pub fn new(first: &str, last: Option<&str>) -> Result<Self, String> {
        let first = first.trim();
        if first.is_empty() {
            return Err("First name is required".to_string());
        }

        let first = first.to_string();
        let last = last.map(|l| l.trim().to_string()).filter(|l| !l.is_empty());

        let full_name = match &last {
            Some(l) => format!("{} {}", first, l),
            None => first.clone(),
        };

        Ok(PersonName { first, last, full_name })
    }

    /// Creates a `PersonName` from a full name string.
    ///
    /// Splits the string into first and last names. Multiple consecutive spaces
    /// are collapsed to a single space.
    ///
    /// # Arguments
    ///
    /// * `full_name` - A full name string (e.g., "David Heinemeier Hansson")
    ///
    /// # Returns
    ///
    /// `Some(PersonName)` if the string contains a non-empty first name,
    /// `None` if the string is empty or contains only whitespace.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::parse("Will St. Clair").unwrap();
    /// assert_eq!(person.first(), "Will");
    /// assert_eq!(person.last(), Some("St. Clair"));
    /// ```
    pub fn parse(full_name: &str) -> Option<Self> {
        let trimmed = full_name.trim();
        if trimmed.is_empty() {
            return None;
        }

        // Normalize whitespace: collapse multiple spaces to single space
        let normalized = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");

        // Split on first whitespace
        let mut parts = normalized.splitn(2, ' ');
        let first = parts.next()?;
        let last = parts.next();

        Self::new(first, last).ok()
    }

    /// Returns the first name.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.first(), "David");
    /// ```
    pub fn first(&self) -> &str {
        &self.first
    }

    /// Returns the last name, if present.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.last(), Some("Heinemeier Hansson"));
    /// ```
    pub fn last(&self) -> Option<&str> {
        self.last.as_deref()
    }

    /// Returns the full name string.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.full(), "David Heinemeier Hansson");
    /// ```
    pub fn full(&self) -> &str {
        &self.full_name
    }

    /// Returns the familiar format: first name + last initial.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.familiar(), "David H.");
    /// ```
    pub fn familiar(&self) -> String {
        match &self.last {
            Some(last) => format!("{} {}.", self.first, last.chars().next().unwrap()),
            None => self.first.clone(),
        }
    }

    /// Returns the abbreviated format: first initial + last name.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.abbreviated(), "D. Heinemeier Hansson");
    /// ```
    pub fn abbreviated(&self) -> String {
        match &self.last {
            Some(last) => format!("{}. {}", self.first.chars().next().unwrap(), last),
            None => self.first.clone(),
        }
    }

    /// Returns the sorted format: last name, first name.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.sorted(), "Heinemeier Hansson, David");
    /// ```
    pub fn sorted(&self) -> String {
        match &self.last {
            Some(last) => format!("{}, {}", last, self.first),
            None => self.first.clone(),
        }
    }

    /// Returns the initials of the name.
    ///
    /// Ignores content in parentheses and brackets.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::parse("David Heinemeier Hansson").unwrap();
    /// assert_eq!(person.initials(), "DHH");
    /// ```
    pub fn initials(&self) -> String {
        let cleaned = remove_bracketed_content(self.full_name.as_str());
        let re = Regex::new(r"([\w])[\w]*").unwrap();
        re.captures_iter(&cleaned)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str()))
            .collect()
    }

    /// Returns a mentionable version: lowercase familiar name without spaces.
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.mentionable(), "davidh");
    /// ```
    pub fn mentionable(&self) -> String {
        self.familiar()
            .chars()
            .rev()
            .skip(1) // skip the last character (the period from familiar)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>()
            .replace(" ", "")
            .to_lowercase()
    }

    /// Returns the possessive form of the name.
    ///
    /// Uses the default format (full name).
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.possessive(), "David Heinemeier Hansson's");
    /// ```
    pub fn possessive(&self) -> String {
        self.possessive_form(PersonNameForm::Full)
    }

    /// Returns the possessive form of the name in the specified format.
    ///
    /// Names ending in 's' get only an apostrophe; others get "'s".
    ///
    /// # Example
    ///
    /// ```rust
    /// use name_of_person::PersonName;
    ///
    /// let person = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
    /// assert_eq!(person.possessive_form(name_of_person::PersonNameForm::First), "David's");
    /// ```
    pub fn possessive_form(&self, form: PersonNameForm) -> String {
        let name = match form {
            PersonNameForm::Full => self.full().to_string(),
            PersonNameForm::First => self.first().to_string(),
            PersonNameForm::Last => self.last().unwrap_or(self.first()).to_string(),
            PersonNameForm::Familiar => self.familiar(),
            PersonNameForm::Abbreviated => self.abbreviated(),
            PersonNameForm::Sorted => self.sorted(),
            PersonNameForm::Initials => self.initials(),
        };

        if name.to_lowercase().ends_with('s') {
            format!("{}'{}", name, "")
        } else {
            format!("{}'{}", name, "s")
        }
    }
}

impl fmt::Display for PersonName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.full_name)
    }
}

impl AsRef<str> for PersonName {
    fn as_ref(&self) -> &str {
        &self.full_name
    }
}

/// Helper function to remove content in parentheses and brackets
fn remove_bracketed_content(s: &str) -> String {
    let mut result = String::new();
    let mut in_paren = 0;
    let mut in_brack = 0;

    for c in s.chars() {
        match c {
            '(' => in_paren += 1,
            ')' if in_paren > 0 => in_paren -= 1,
            '[' => in_brack += 1,
            ']' if in_brack > 0 => in_brack -= 1,
            _ if in_paren == 0 && in_brack == 0 => result.push(c),
            _ => {}
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_name_required() {
        assert!(PersonName::new("", None).is_err());
        assert!(PersonName::new("   ", None).is_err());
    }

    #[test]
    fn test_last_name_optional() {
        assert!(PersonName::new("David", None).is_ok());
    }

    #[test]
    fn test_full_name() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.full(), "David Heinemeier Hansson");
        assert_eq!(name.to_string(), "David Heinemeier Hansson");
    }

    #[test]
    fn test_first_and_last() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.first(), "David");
        assert_eq!(name.last(), Some("Heinemeier Hansson"));
    }

    #[test]
    fn test_familiar() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.familiar(), "David H.");
    }

    #[test]
    fn test_abbreviated() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.abbreviated(), "D. Heinemeier Hansson");
    }

    #[test]
    fn test_sorted() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.sorted(), "Heinemeier Hansson, David");
    }

    #[test]
    fn test_initials() {
        let name = PersonName::parse("David Heinemeier Hansson").unwrap();
        assert_eq!(name.initials(), "DHH");
    }

    #[test]
    fn test_initials_with_parentheses() {
        let name = PersonName::parse("Conor Muirhead (Basecamp)").unwrap();
        assert_eq!(name.initials(), "CM");
    }

    #[test]
    fn test_initials_with_brackets() {
        let name = PersonName::parse("Conor Muirhead [Basecamp]").unwrap();
        assert_eq!(name.initials(), "CM");
    }

    #[test]
    fn test_mentionable() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.mentionable(), "davidh");
    }

    #[test]
    fn test_possessive() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.possessive(), "David Heinemeier Hansson's");
    }

    #[test]
    fn test_possessive_first() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.possessive_form(PersonNameForm::First), "David's");
    }

    #[test]
    fn test_possessive_last() {
        let name = PersonName::new("David", Some("Heinemeier Hansson")).unwrap();
        assert_eq!(name.possessive_form(PersonNameForm::Last), "Heinemeier Hansson's");
    }

    #[test]
    fn test_possessive_ending_in_s() {
        let name = PersonName::new("James", None).unwrap();
        assert_eq!(name.possessive(), "James'");
    }

    #[test]
    fn test_parse_full_name() {
        let name = PersonName::parse("Will St. Clair").unwrap();
        assert_eq!(name.first(), "Will");
        assert_eq!(name.last(), Some("St. Clair"));
    }

    #[test]
    fn test_parse_with_spaces() {
        let name = PersonName::parse("  Will     St.   Clair       ").unwrap();
        assert_eq!(name.first(), "Will");
        assert_eq!(name.last(), Some("St. Clair"));
        assert_eq!(name.full(), "Will St. Clair");
    }

    #[test]
    fn test_parse_empty() {
        assert!(PersonName::parse("").is_none());
        assert!(PersonName::parse("   ").is_none());
    }
}
