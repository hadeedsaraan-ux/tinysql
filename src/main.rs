#[derive(Debug, PartialEq)]
enum Token
{
    Create,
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
fn tokenize(input:&str)-> Vec<Token>
{
    let mut tokens: Vec<Token> = Vec:: new();
    let chars: Vec<char>= input.chars().collect();
    let mut i=0;
    while i < chars.len()
    {
        let ch=chars[i];
        match ch
        {
            '(' => tokens.push(Token::Lparen),
            ')' => tokens.push(Token::Rparen),
            ',' => tokens.push(Token::Comma),
            ';' => tokens.push(Token::Semicolon),
            '*' => tokens.push(Token::Star),
            '=' => tokens.push(Token::Eq),
            ' ' => {},
             _ => {},
        }
        i += 1;
    }
   tokens
}
fn main ()
{
    let toks=tokenize(" ( , * ; = )");
    println!("The Token Name is {:?}", toks);
}