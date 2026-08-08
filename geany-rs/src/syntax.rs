//! Syntax highlighting keyword/type/builtin tables per language.

use crate::filetype::Filetype;

#[derive(Debug, Clone)]
pub struct SyntaxHighlight {
    pub keywords: Vec<&'static str>,
    pub types: Vec<&'static str>,
    pub builtins: Vec<&'static str>,
}

impl SyntaxHighlight {
    pub fn for_filetype(ft: Filetype) -> Self {
        match ft {
            Filetype::Rust => Self {
                keywords: vec![
                    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                    "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
                    "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
                    "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
                    "where", "while", "macro_rules!",
                ],
                types: vec![
                    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
                    "usize", "f32", "f64", "bool", "char", "str", "String", "Vec", "Option",
                    "Result", "Box", "Rc", "Arc", "HashMap", "HashSet",
                ],
                builtins: vec![
                    "println!", "print!", "eprintln!", "eprint!", "format!", "vec!", "panic!",
                    "assert!", "debug_assert!", "todo!", "unimplemented!", "unreachable!",
                    "dbg!", "include_str!", "env!",
                ],
            },
            Filetype::Python => Self {
                keywords: vec![
                    "False", "None", "True", "and", "as", "assert", "async", "await", "break",
                    "class", "continue", "def", "del", "elif", "else", "except", "finally",
                    "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
                    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
                ],
                types: vec![
                    "int", "float", "str", "bool", "list", "dict", "tuple", "set", "bytes",
                    "object", "type",
                ],
                builtins: vec![
                    "print", "len", "range", "enumerate", "zip", "map", "filter", "sorted",
                    "reversed", "open", "input", "int", "float", "str", "list", "dict", "set",
                    "tuple",
                ],
            },
            Filetype::JavaScript | Filetype::TypeScript => Self {
                keywords: vec![
                    "async", "await", "break", "case", "catch", "class", "const", "continue",
                    "debugger", "default", "delete", "do", "else", "enum", "export", "extends",
                    "false", "finally", "for", "function", "if", "import", "in", "instanceof",
                    "let", "new", "null", "return", "static", "super", "switch", "this",
                    "throw", "true", "try", "typeof", "undefined", "var", "void", "while",
                    "with", "yield",
                ],
                types: vec![
                    "string", "number", "boolean", "object", "function", "Symbol", "any", "void",
                    "never", "unknown",
                ],
                builtins: vec![
                    "console", "Math", "JSON", "Array", "Object", "String", "Number", "Boolean",
                    "Date", "RegExp", "Map", "Set", "Promise", "Error",
                ],
            },
            Filetype::C | Filetype::Cpp => Self {
                keywords: vec![
                    "auto", "break", "case", "char", "const", "continue", "default", "do",
                    "double", "else", "enum", "extern", "float", "for", "goto", "if", "inline",
                    "int", "long", "register", "return", "short", "signed", "sizeof", "static",
                    "struct", "switch", "typedef", "union", "unsigned", "void", "volatile",
                    "while", "class", "public", "private", "protected", "virtual", "friend",
                    "namespace", "template", "try", "catch", "throw", "using", "constexpr",
                    "nullptr",
                ],
                types: vec![
                    "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t",
                    "uint64_t", "size_t", "ptrdiff_t", "FILE", "bool", "true", "false",
                ],
                builtins: vec![
                    "printf", "scanf", "malloc", "free", "memcpy", "memset", "strlen", "strcpy",
                    "fopen", "fclose",
                ],
            },
            _ => Self {
                keywords: vec![],
                types: vec![],
                builtins: vec![],
            },
        }
    }

    pub fn is_keyword(&self, word: &str) -> bool {
        self.keywords.contains(&word)
    }
    pub fn is_type(&self, word: &str) -> bool {
        self.types.contains(&word)
    }
    pub fn is_builtin(&self, word: &str) -> bool {
        self.builtins.contains(&word)
    }
}
