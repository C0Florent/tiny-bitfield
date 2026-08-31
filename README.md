## `tiny-bitfield`

A simple crate to read (decode) bitfields stored as unsigned ints, designed for
small bitfields (a few bytes long).

This crate focuses on visual explicitness and ease of use (not having to manually count bits or write bitmasks), with as many compile time checks as possible, so that if it both looks correct to the eye and compiles, it's almost guaranteed to be correct.
Works for input types `u8` to `u128`, extracts fields as unsigned ints and bool only (for now)

### Examples

Basic use: split a number in fields, keep the one-character variable names
```rust
use tiny_bitfield::bitfield_read;

// split a u8 in its higher and lower half
bitfield_read!(0b10100101 : hhhhllll);

assert_eq!(h, 0b1010);
assert_eq!(l, 0b0101);
```

In the example above, the bit pattern is 8 characters long, so the type of the bitfield is compile-time checked to be a `u8`, and then the macro expansion creates two variables `h` and `l` which contain the bits as described in the bit pattern.

You can also rename fields:
```rust
use tiny_bitfield::bitfield_read;

// same as previous, but rename the bound variables
bitfield_read!(0b10100101 : hhhhllll (hi = h; lo = l));

assert_eq!(hi, 0b1010);
assert_eq!(lo, 0b0101);
```

Changing the type of a field:
```rust
use tiny_bitfield::bitfield_read;

// split a u16 in 4 4-bit fields (whitespace in the bit pattern is ignored)
bitfield_read!(0b1111_0000_1001_0110 : aaaabbbb ccccdddd (a: u8; c: u32));

assert_eq!(a, 0b1111_u8);
assert_eq!(b, 0u16);
assert_eq!(c, 0b1001_u32);
assert_eq!(d, 0b0110_u16);
```

And lastly, rename + retype:
```rust
use tiny_bitfield::bitfield_read;

// underscores can be used to ignore bits
bitfield_read!(0b10_11_11_01 : tf____zo (
    tru: bool = t;
    fals: bool = f;
    zero = z;
    one: u16 = o;
));

assert!(tru);
assert!(!fals);
assert_eq!(zero, 0u8);
assert_eq!(one, 1u16);
```

Read the full documentation for further information on what's allowed and what's compile-time checked for you.

### Potential future features / TODOs

- Attribute/derive macros for single elem tuple structs (newtype wrappers)
  Would allow to "reuse" a bitfield pattern, and potentially have setters too
- Reading into user-defined types (instead of only `bool` and `u8` to `u128`)
  Could work as a subtrait of `Into`/`From` which also has a `BITS` associated constant for compile time bit width checks
- Attribute macro to put on struct fields to mark them as bitfields and "automatically" generate a newtype wrapper without having to define a separate struct explicitly
- Scoped error messages (use something more elaborate than `panic!` in the proc macro crate)
