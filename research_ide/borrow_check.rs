fn main() {

    let mut name: String = String::from("Orange"); // OWNER

    // {
    let mut first: &mut String = &mut name; // MUTABLE REF of OWNER [&mut]

    // {
    let second: &String = &first;   // IMMUT REF of MUT REF [&&mut], scoped by `first`
    println!("{}", second);

    let third: &String = &first;    // IMMUT REF of MUT REF [&&mut], scoped by `first`
    println!("{}", third);

    println!("{}", second);         // ALLOWED, since both are immutable
    // }

    // {
    let fourth: &mut &mut String = &mut first;  // MUT REF of MUT REF [&mut &mut] (only if `first` = mut); `second` and `third` end HERE!
    **fourth = String::from("Apple");           // changing the original data the OWNER holds
    println!("{}", fourth);
    // }

    first.push_str(" Juice");   // `fourth` ends HERE!
    println!("{}", first);

    // {
    let fifth: &mut String = &mut *first; // MUTABLE REF of OWNER [&mut] (through dereferencing `first`), scoped by `first`
    println!("{}", fifth);
    // }

    println!("{}", first); // `fifth` ends HERE!
    // }

    // {
    let sixth: &String = &name; // IMMUTABLE REF of OWNER; `first` ends HERE!
    println!("{}", sixth);
    // }

}
