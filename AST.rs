#[derive(Debug)]
enum statements {
    function(String),    // villeicht noch werte aber wenn dann später
    declareVariable(String, String),   // ist jetzt basic value i64: 0, string: ""            (Name, Typ)
    changeVariable(String, String)                       // jetzt hier wird sie verändert     (Name, Wert)

}

struct Program {
    let mut body = Vec::new();
}

pub fn createAST(tokens : &str) {
    //
}