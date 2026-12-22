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
#[derive(Debug, PartialEq, Clone)]
enum ColType
{
Int,
Text,
}
#[derive(Debug, PartialEq, Clone)]
struct Columndef
{
name: String,
col_type:ColType,
}
#[derive(Debug, PartialEq, Clone)]
enum Value
{
    Int(i32),
    Text(String),
}
#[derive(Debug, PartialEq, Clone)]
struct WhereClause
{
    col: String,
    val: Value,
}
#[derive(Debug, PartialEq, Clone)]
enum Statement
{
    CreateTable { name: String, columns: Vec<Columndef> },
    Insert { table: String, values: Vec<Value> },
    Select { table: String, where_clause: Option<WhereClause> },
}
fn tokenize(input:&str)-> Vec<Token>
{
    let mut tokens: Vec<Token> = Vec:: new();
    let chars: Vec<char>= input.chars().collect();
    let mut i=0;
    while i < chars.len()
    {
        let ch=chars[i];
        if ch.is_ascii_digit ()
        {
            let mut num_str= String::new();
            while i < chars.len() && chars[i].is_ascii_digit()
            {
                num_str.push(chars[i]);
                i+=1;
            }
            let n: i32= num_str.parse().unwrap();
            tokens.push(Token::Num(n));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_'
        {
        let mut word= String:: new();
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
        {
        word.push(chars[i]);
        i += 1;}
        let tok=match word.to_uppercase().as_str()
        {
        "CREATE" =>Token::Create,
        "TABLE"  =>Token::Table,
        "INT"    =>Token::Int,
        "TEXT"   =>Token::Text,
        "INSERT" =>Token::Insert,
        "INTO"   =>Token::Into,
        "VALUES" =>Token::Values,
        "SELECT" =>Token::Select,
        "FROM"   =>Token::From,
        "WHERE"  =>Token::Where,
        _ => Token::Ident(word),
        };
        tokens.push(tok);
        continue;
    }
    if ch == '\''
    {
        i += 1;
        let mut text = String:: new();
        while i < chars.len() && chars[i] != '\''
        {
        text.push(chars[i]);
        i +=1;
        }
        if i < chars.len() && chars[i] == '\''
        {
        i +=1;
        }
        tokens.push(Token::Str(text));
        continue;
    }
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
fn parse(tokens: &[Token]) -> Result<Statement, String>
{
match tokens.get(0)
{
Some(Token::Select) => parse_select(tokens),
_ => Err(String::from("Expected SELECT, INSERT, or CREATE")),
}
}
fn parse_select(tokens: &[Token]) -> Result<Statement, String>
{
if tokens.get(1) != Some(&Token::Star)
{ return Err(String::from("Expected '*'")); }
if tokens.get(2) != Some(&Token::From)
{ return Err(String::from("Expected FROM")); }
let table = match tokens.get(3) 
{
Some(Token::Ident(s)) => s.clone(),
_ => return Err(String::from("Expected table name"))
};
if tokens.get(4) != Some(&Token::Semicolon) || tokens.len() != 5
{ return Err(String::from("Expected ';'")); }
Ok(Statement::Select { table, where_clause: None })
}
fn main ()
{
    let toks=tokenize("SELECT * FROM users;");
    println!("{:?}", parse(&toks));
}




