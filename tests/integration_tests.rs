use name_of_person::{PersonName, PersonNameForm};

#[test]
fn test_complete_name_workflow() {
    let person = PersonName::parse("David Heinemeier Hansson").expect("Should create person");

    assert_eq!(person.first(), "David");
    assert_eq!(person.last(), Some("Heinemeier Hansson"));
    assert_eq!(person.full(), "David Heinemeier Hansson");
    assert_eq!(person.initials(), "DHH");
    assert_eq!(person.familiar(), "David H.");
    assert_eq!(person.abbreviated(), "D. Heinemeier Hansson");
    assert_eq!(person.sorted(), "Heinemeier Hansson, David");
    assert_eq!(person.mentionable(), "davidh");
    assert_eq!(person.possessive(), "David Heinemeier Hansson's");
}

#[test]
fn test_single_name() {
    let person = PersonName::new("David", None).expect("Should create person");

    assert_eq!(person.first(), "David");
    assert_eq!(person.last(), None);
    assert_eq!(person.full(), "David");
    assert_eq!(person.familiar(), "David");
    assert_eq!(person.abbreviated(), "David");
    assert_eq!(person.sorted(), "David");
    assert_eq!(person.initials(), "D");
}

#[test]
fn test_possessive_variants() {
    let person = PersonName::new("Jason", Some("Fried")).expect("Should create person");

    assert_eq!(person.possessive_form(PersonNameForm::Full), "Jason Fried's");
    assert_eq!(person.possessive_form(PersonNameForm::First), "Jason's");
    assert_eq!(person.possessive_form(PersonNameForm::Last), "Fried's");
    assert_eq!(person.possessive_form(PersonNameForm::Familiar), "Jason F.'s");
    assert_eq!(person.possessive_form(PersonNameForm::Abbreviated), "J. Fried's");
    assert_eq!(person.possessive_form(PersonNameForm::Sorted), "Fried, Jason's");
}

#[test]
fn test_name_with_multiple_word_last_name() {
    let person = PersonName::parse("Will St. Clair").expect("Should create person");

    assert_eq!(person.first(), "Will");
    assert_eq!(person.last(), Some("St. Clair"));
    assert_eq!(person.familiar(), "Will S.");
    assert_eq!(person.abbreviated(), "W. St. Clair");
    assert_eq!(person.sorted(), "St. Clair, Will");
}

#[test]
fn test_whitespace_normalization() {
    let person = PersonName::parse("  Will     St.   Clair       ").expect("Should create person");

    assert_eq!(person.first(), "Will");
    assert_eq!(person.last(), Some("St. Clair"));
    assert_eq!(person.full(), "Will St. Clair");
}

#[test]
fn test_initials_with_special_characters() {
    let person1 = PersonName::parse("Conor Muirhead (Basecamp)").expect("Should create person");
    assert_eq!(person1.initials(), "CM");

    let person2 = PersonName::parse("Conor Muirhead [Basecamp]").expect("Should create person");
    assert_eq!(person2.initials(), "CM");

    let person3 = PersonName::parse("Conor Muirhead !").expect("Should create person");
    assert_eq!(person3.initials(), "CM");
}

#[test]
fn test_possessive_with_s_ending() {
    let person = PersonName::parse("Foo Bars").expect("Should create person");
    assert_eq!(person.possessive(), "Foo Bars'");

    let person2 = PersonName::new("James", None).expect("Should create person");
    assert_eq!(person2.possessive(), "James'");
}

#[test]
fn test_display_trait() {
    let person = PersonName::new("David", Some("Heinemeier Hansson")).expect("Should create person");
    assert_eq!(format!("{}", person), "David Heinemeier Hansson");
}

#[test]
fn test_as_ref_trait() {
    let person = PersonName::new("David", Some("Heinemeier Hansson")).expect("Should create person");
    let s: &str = person.as_ref();
    assert_eq!(s, "David Heinemeier Hansson");
}

#[test]
fn test_equality() {
    let person1 = PersonName::new("David", Some("Heinemeier Hansson")).expect("Should create person");
    let person2 = PersonName::new("David", Some("Heinemeier Hansson")).expect("Should create person");
    assert_eq!(person1, person2);
}

#[test]
fn test_clone() {
    let person = PersonName::new("David", Some("Heinemeier Hansson")).expect("Should create person");
    let cloned = person.clone();
    assert_eq!(person, cloned);
}
