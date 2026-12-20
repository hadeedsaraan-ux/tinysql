#[derive(Debug, PartialEq)]
enum Token
{
    Creat,
    Table,
    Int,
    Text,
    Insert,
    Into,
    Values,
    Select,
    From,
    Where,
    Lparen,
    Rparen,
    Comma,
    Semicolon,
    Star,
    Eq,
    Ident(String),
    Num(i32),
    Str(String),
}
fn main ()
{
    let tok=Token :: Select;
    println!("The Token Name is{:?}", tok);
}