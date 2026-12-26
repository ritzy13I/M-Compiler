#[derive(Debug)]
pub enum Token {
    number(i64),
    word(String),
    unknown(char),
    plus,  // '+'
    minus, // '-'
    tim,   // '*'
    div,   // '/'
    eq,    // '='
    semi,  // ';'
    klar,  // '('
    klal,  // ')'
    spiklar, // '{'
    spiklal // '}'
}

fn lexCode(code : &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = code.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\n' | '\r' | '\t' => {
                chars.next();
            }

            '+' => {
                tokens.push(Token::plus);
                chars.next();
            }

            '-' => {
                tokens.push(Token::minus);
                chars.next();
            }

            '*' => {
                tokens.push(Token::tim);
                chars.next();
            }

            '/' => {
                tokens.push(Token::div);
                chars.next();
            }

            ';' => {
                tokens.push(Token::semi);
                chars.next();
            }
            
            '(' => {
                tokens.push(Token::klar);
                chars.next();
            }

            ')' => {
                tokens.push(Token::klal);
                chars.next();
            }

            '{' => {
                tokens.push(Token::spiklar);
                chars.next();
            }

            '}' => {
                tokens.push(Token::spiklal);
                chars.next();
            }

            'a'..='z' | 'A'..='Z' | '_' => {
                let mut word = String::new();

                while let Some(&next_c) = chars.peek() {
                    if next_c.is_alphanumeric() || next_c == '_' {
                        word.push(next_c);
                        chars.next();
                    } else {
                        break;
                    }
                }

                tokens.push(Token::word(word))
            }

            '0'..='9' => {
                let mut number = String::new();

                while let Some(&next_c) = chars.peek() {
                    if next_c.is_ascii_digit() {
                        number.push(next_c);
                        chars.next();
                    } else {
                        break;
                    }

                    if let Ok(num) = number.parse::<i64>() {
                        tokens.push(Token::number(num));
                    }
                }
            }

            // HIER IST ENDE

            _ => {
                tokens.push(Token::unknown(c));
                chars.next();
            }

        }
    }

    return tokens;
}

pub fn lex(code: &str) -> Vec<Token> {
    println!("Code is being processed:\n {}", code);

    let mut tokens = Vec::new();
    tokens = lexCode(code);

    println!("{:?}", tokens);

    return tokens;
}

/*
fn main() {
    return 0;
}
*/