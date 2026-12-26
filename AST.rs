#[derive(PartialEq)]
#[derive(Debug)]
pub enum statement {
    function(String),    // villeicht noch werte aber wenn dann später
    end(i64)
}

use crate::lexer::Token;

#[derive(Debug)]
pub struct functions {
    pub name : String,
    pub args : Vec<String>,
    pub statements: Vec<statement>,
}

#[derive(Debug)]
pub struct Program {
    pub body : Vec<functions>,
}

pub fn createAST(tokens : &[Token]) -> Program {
    let mut program = Program {body : Vec::new()};

    let mut i = 0;
    let mut current = None;
    let mut braceDepth = 0;

    while i < tokens.len() {
        match &tokens[i] {
            Token::word(text) if text == "fn" => {
                if let Some(Token::word(Name)) = tokens.get(i+1) {
                    program.body.push(functions {name : Name.clone(), args : Vec::new(), statements : Vec::new()});
                    current = Some(program.body.len() - 1);

                    i+=1;

                }

                // jetzt erstmal args überspringen
                i+=2;
            }

            Token::spiklar => {
                current = Some(program.body.len() - 1);
                braceDepth += 1;
            }

            Token::spiklal => {
                if braceDepth > 0 {
                    braceDepth -= 1;
                }

                if braceDepth == 0{
                    current = None;
                }
            }

            Token::word(text) if text == "return" && braceDepth == 1 => {
                if let (Some(function_index), Some(Token::number(num))) = (current, tokens.get(i + 1)) {
                    program.body[function_index].statements.push(statement::end(*num));

                    i+=1;
                }
            }




            _ => {}

            
        }
        i += 1;

    }


    return program;
}
