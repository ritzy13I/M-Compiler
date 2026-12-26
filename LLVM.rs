use crate::AST::{statement, Program};

pub fn createLLVMscript(program : &Program) -> String {
    let mut i = 0;

    let mut script = String::new();

    while i < program.body.len() {
        // hier jetzt alles in einer function
        let mut j = 0;
        while j < program.body[i].statements.len() {
            if program.body[i].name == "main" {
                script.push_str("define i32 @main() {\nentry:\n");
            }

            if let statement::end(_) = &program.body[i].statements[j] {
                script.push_str(&format!("ret i32 0\n}}\n"));
            }

            j+=1;
        } 

        i+=1;
    }

    return script;
}

//       Program { body: [functions { name: "main", args: [], statements: [ret(0)] }] }