# Name of Person - Rust Port

Presenting names for applications where a basic model of first and last name(s) combined is sufficient. This is a Rust port of the original [Basecamp name_of_person gem](https://github.com/basecamp/name_of_person).

## Features

The `PersonName` struct provides various formatting options for names:

```rust
use name_of_person::PersonName;

let person = PersonName::parse("David Heinemeier Hansson").unwrap();

person.full()        // "David Heinemeier Hansson"
person.first()       // "David"
person.last()        // Some("Heinemeier Hansson")
person.initials()    // "DHH"
person.familiar()    // "David H."
person.abbreviated() // "D. Heinemeier Hansson"
person.sorted()      // "Heinemeier Hansson, David"
person.mentionable() // "davidh"
person.possessive()  // "David Heinemeier Hansson's"
```

### Possessive Forms

The `possessive()` method works with various name formats:

```rust
person.possessive_form(PersonNameForm::Full)        // "David Heinemeier Hansson's"
person.possessive_form(PersonNameForm::First)       // "David's"
person.possessive_form(PersonNameForm::Last)        // "Hansson's"
person.possessive_form(PersonNameForm::Initials)    // "DHH's"
person.possessive_form(PersonNameForm::Sorted)      // "Heinemeier Hansson, David's"
person.possessive_form(PersonNameForm::Abbreviated) // "D. Heinemeier Hansson's"
```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
name_of_person = "1.0"
```

## Usage

### Creating a PersonName

```rust
use name_of_person::PersonName;

// From a full name string
let person = PersonName::parse("David Heinemeier Hansson")?;

// With explicit first and last names
let person = PersonName::new("David", Some("Heinemeier Hansson"));

// With just a first name
let person = PersonName::new("David", None);
```

### Accessing Name Components

```rust
person.first()      // "David"
person.last()       // Some("Heinemeier Hansson")
person.full()       // "David Heinemeier Hansson"
person.as_str()     // "David Heinemeier Hansson"
```

### Name Formatting

All formatting methods return a `String`:

- `familiar()` - First name + last initial ("David H.")
- `abbreviated()` - First initial + last ("D. Heinemeier Hansson")
- `sorted()` - Last, First for sorting ("Heinemeier Hansson, David")
- `initials()` - Name initials ("DHH")
- `mentionable()` - Lowercase for mentions ("davidh")

## Behavior Notes

- The first name is required; creating a `PersonName` with an empty first name returns an error
- Last name is optional and can be `None`
- Whitespace is normalized (multiple spaces collapsed to single spaces)
- Parentheses and brackets in names are ignored when calculating initials
- Names ending in 's' get a possessive apostrophe only: "James'" (not "James's")
- The `mentionable` format removes spaces and converts to lowercase

## License

Name of Person is released under the [MIT License](LICENSE.md).

## Note

This is a direct port of the original Ruby gem functionality to Rust. For the original gem, see [basecamp/name_of_person](https://github.com/basecamp/name_of_person).
