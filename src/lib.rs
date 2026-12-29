//! # README copy (for doctests and quick reference)
//!
#![doc = include_str!("../README.md")]
//!
//! # Bit pattern & rename/retype block syntax
//!
//! All macros of this crate (for now there's only one but more are to come)
//! use the same bit pattern and field renaming/retyping syntax, so to avoid
//! duplication of documentation, it is explained here.
//!
//! ## Bit pattern
//!
//! The bit pattern is one or more
//! [identifiers](https://doc.rust-lang.org/reference/identifiers.html#identifiers)
//! that must only use valid [`XID_START` or underscore
//! characters](https://doc.rust-lang.org/reference/identifiers.html#r-ident.profile)
//! (the character set which is allowed as the first character of an identifer),
//! which for example excludes characters 0 to 9 (because identifiers can't start
//! with a number).<br>
//! This restriction exists because all characters of the bit pattern will be used
//! as the first character of an identifier (unless [renamed](#renameretype-block)),
//! so we check it manually to avoid generating code that results in compiler
//! errors about invalid characters.
//!
//! Characters are extracted from the one or more identifiers from left to
//! right, ignoring the separation between identifiers (`aa bb cc dd` will read
//! the exact same as `aabbccdd`, spacing can be used to freely format the bit
//! pattern in the way you see fit).
//!
//! As of now, bit patterns have to be made of 1, 8, 16, 32, 64 or 128 characters
//! (adding up the characters of each identifier in case there are several), and
//! the length of the bit pattern determines the type that will be used in the
//! whole macro invocation (1 for bool (this is not a very useful one), 8 for u8,
//! 16 for u16, etc.), and any expression decoded by a bit pattern will be
//! type-checked to match the type of the bit pattern (so you will have to manually
//! cast your values in case you really want to decode a value with a bit
//! pattern that doesn't match its width)
//!
//! Each character of the bit pattern assigns a bit to a field, from most
//! significant to least significant bit (the same order as in numeric literals).
//! Underscores can be used to ignore bits.<br>
//! For example in a `u8` bit pattern: `aaab__cc` maps the three most significant
//! bits to a field `a`, the fourth most significant to `b`, ignore the two next bits,
//! and name the two least significant bits `c`.<br>
//! Characters other than underscore can only be used consecutively (`aaabbbaa`
//! is an error: it would mean `a` is a some sort of disjoint field, which is not
//! handled as of now).
//!
//! Once this bit pattern is parsed, you have completely defined all the fields
//! of the bit pattern, assigned them a 1-character name, and they all have by
//! default the type inferred from the bit pattern length (so for example, with a
//! 16-bit bit pattern, all fields default to a `u16` type, even those that take
//! up less than 8 bits).
//!
//! ## Rename/retype block
//!
//! After the bit pattern, you have the option to rename fields away from their
//! 1-character name, or change their type, or both. This rename/retype block is
//! optional and works on a per-field basis, so you are free to only rename one
//! field, only retype another, and leave others unchanged, or any combination you wish.
//!
//! Renames/retypes have to be in a block (in parentheses, or square brackets, or braces),
//! containing zero or more individual rename/retype/both (which affect a single field)
//! separated by semicolons.
//!
//! There are three forms of rename/retypes:
//! - Rename only `new_name = n`: changes the name of the field `n` to `new_name`
//! - Retype only `n: u8` changes the type of `n` to be `u8`
//! - Rename and retype `new_name: u8 = n` both of the operations above
//!
//! New names are unrestricted and allow you to give more meaningful names
//! to fields.
//!
//! New types can (for now) only be `bool` and unsigned types `u8` to `u128`.
//! Reassigned types are specifically checked to make sense: the type has to have
//! enough bits to fit the entire field (since the width of the field is already
//! known by the macro, and we only allow builtin types, this is trivial to check).<br>
//! This means you can't accidentally mark a 9-bit field as `u8`, and only
//! 1-bit fields can be marked as `bool`.

/// Bind local variables from decoding a value with the given bit pattern
///
/// This macro will split the value according to the specified bit pattern
/// and rename/retypes (as defined in the
/// [top-level docs](self#bit-pattern--renameretype-block-syntax)): the value is moved,
/// and new local variables are brought to scope with the name defined in the
/// bit pattern (+ optional rename), with the type they were defined to have.
///
/// # Syntax
/// `bitfield_read!(` \<value\> `:` \<bit pattern + rename/retype block\> `);`
///
/// The value will only be evaluated in single time: in case it is a function call,
/// the function will be called once, and the result will be stored to be split in
/// fields).
pub use tiny_bitfield_proc_macro::bitfield_read;

pub use tiny_bitfield_proc_macro::bitfield_newtype;

pub trait BitFieldNewtype: Copy {
    type SplitFields: SplitBitField<From = Self>;

    fn split(self) -> Self::SplitFields;
}

pub trait SplitBitField {
    type From;

    fn pack(self) -> Self::From;
}
