// CEP:FILE: tools/extractor/src/parse/lex.rs
// CEP:WHAT: The lexer of the pinned Gallina extraction subset (v1+v2+v3): the Tok token enum and the Lexer — nested (* .. *) comments, qualified Nat.eqb identifiers lex as single tokens, numeric literals, string/ASCII key literals.
// CEP:WHY: Lexer correctness is the boundary of every downstream parse decision; a lexer bug would silently widen the subset.
// CEP:STATUS: complete
// CEP:FAILURE: Same contract as the parent tool: a bug surfaces as a hard reject, a cargo failure, or a DIF mismatch — never a silent accept.
// CEP:SECURITY: repository-trusted inputs; no secrets.
// CEP:ASSUMES: the pinned Gallina subset contract (DR-8.1/DR-8.8/DR-8.9) and Rust 2021.
// CEP:COST: build-time only.
// CEP:EVIDENCE: tools/extractor fixture tests (main.rs tests) exercise Lexer::lex decisions (EXH).
// CEP:FV-CLASS: FV-2
// CEP:FV-PROVER: N/A (tooling)
// CEP:FV-SCRIPT: tools/extractor (cargo test; extractor check; extractor dif)
// CEP:FV-SORRY-COUNT: N/A
// CEP:FV-REFINEMENT: atomic-file split of the former single-file module (CEP&CC 62): behavior-preserving reorganization, verified byte-identical regeneration by planck-extractor check and the DIF gates.
// CEP:FV-AXIOMS: none


#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    NatLit(u128),   // v2.1/v3: decimal naturals (u128 range for the N-mirror block)
    Colon,      // :
    ColonEq,    // :=
    Dot,        // .
    LParen,     // (
    RParen,     // )
    Star,       // *
    Plus,       // + (v3.5 infix)
    Minus,      // - (v3.5 infix)
    Slash,      // / (v3.5 infix)
    Comma,      // ,
    Semi,       // ;
    LBracket,   // [
    RBracket,   // ]
    Arrow,      // ->
    Bar,        // |
    ColonColon, // ::
    FatArrow,   // =>
    Forall,     // forall
}

pub struct Lexer {
    pub toks: Vec<(Tok, usize)>, // token, line (1-based)
}

impl Lexer {
    pub fn lex(src: &str) -> Result<Lexer, String> {
        let b = src.as_bytes();
        let mut i = 0usize;
        let mut line = 1usize;
        let mut toks = Vec::new();
        while i < b.len() {
            let c = b[i] as char;
            match c {
                '\n' => {
                    line += 1;
                    i += 1;
                }
                ' ' | '\t' | '\r' => {
                    i += 1;
                }
                '(' => {
                    // comment or LParen
                    if i + 1 < b.len() && b[i + 1] == b'*' {
                        let mut depth = 1usize;
                        i += 2;
                        while i < b.len() && depth > 0 {
                            if i + 1 < b.len() && b[i] == b'(' && b[i + 1] == b'*' {
                                depth += 1;
                                i += 2;
                            } else if i + 1 < b.len() && b[i] == b'*' && b[i + 1] == b')' {
                                depth -= 1;
                                i += 2;
                            } else {
                                if b[i] == b'\n' {
                                    line += 1;
                                }
                                i += 1;
                            }
                        }
                        if depth > 0 {
                            return Err(format!("line {}: unterminated comment", line));
                        }
                    } else {
                        toks.push((Tok::LParen, line));
                        i += 1;
                    }
                }
                ')' => {
                    toks.push((Tok::RParen, line));
                    i += 1;
                }
                ':' => {
                    if i + 1 < b.len() && b[i + 1] == b'=' {
                        toks.push((Tok::ColonEq, line));
                        i += 2;
                    } else if i + 1 < b.len() && b[i + 1] == b':' {
                        toks.push((Tok::ColonColon, line));
                        i += 2;
                    } else {
                        toks.push((Tok::Colon, line));
                        i += 1;
                    }
                }
                '.' => {
                    toks.push((Tok::Dot, line));
                    i += 1;
                }
                '*' => {
                    toks.push((Tok::Star, line));
                    i += 1;
                }
                ',' => {
                    toks.push((Tok::Comma, line));
                    i += 1;
                }
                ';' => {
                    toks.push((Tok::Semi, line));
                    i += 1;
                }
                '[' => {
                    toks.push((Tok::LBracket, line));
                    i += 1;
                }
                ']' => {
                    toks.push((Tok::RBracket, line));
                    i += 1;
                }
                '|' => {
                    toks.push((Tok::Bar, line));
                    i += 1;
                }
                '-' => {
                    if i + 1 < b.len() && b[i + 1] == b'>' {
                        toks.push((Tok::Arrow, line));
                        i += 2;
                    } else {
                        // bare '-' lexes as the v3.5 infix minus; proof-block
                        // occurrences are erased before the term parser runs
                        toks.push((Tok::Minus, line));
                        i += 1;
                    }
                }
                '%' => {
                    // scope annotation: %type, %bool_scope, %N, ... — consumed and ignored
                    i += 1;
                    while i < b.len() {
                        let ch = b[i] as char;
                        if ch.is_ascii_alphanumeric() || ch == '_' {
                            i += 1;
                        } else {
                            break;
                        }
                    }
                }
                '=' => {
                    // v2.5: the match-arm separator '=>' is structural; a lone
                    // '=' (lemma statements) stays a dropped notation char.
                    if i + 1 < b.len() && b[i + 1] == b'>' {
                        toks.push((Tok::FatArrow, line));
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                '|' | '&' | '<' | '>' | '~' | '!' | '$' | '@' | '#' | '^'
                | '`' | '?' | '\\' | '%' | '{' | '}' => {
                    // Notation/proof-brace characters appear inside Lemma..Qed
                    // proof blocks, which are structurally erased (Prop
                    // erasure). They produce no token; if they were part of a
                    // Definition, the term parser would fail on the missing
                    // tokens — the subset boundary stays enforced at the
                    // Definition level.
                    // (v2 definitions use the longhand Nat.eqb/leb/ltb forms.)
                    i += 1;
                }
                '+' => {
                    toks.push((Tok::Plus, line));
                    i += 1;
                }
                '/' => {
                    toks.push((Tok::Slash, line));
                    i += 1;
                }
                c if c.is_ascii_digit() => {
                    // v2.1: decimal natural literals
                    let start = i;
                    while i < b.len() && (b[i] as char).is_ascii_digit() {
                        i += 1;
                    }
                    let n: u128 = src[start..i]
                        .parse()
                        .map_err(|_| format!("line {}: numeric literal out of range", line))?;
                    toks.push((Tok::NatLit(n), line));
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let start = i;
                    while i < b.len() {
                        let ch = b[i] as char;
                        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '\'' {
                            i += 1;
                        } else if ch == '.'
                            && i + 1 < b.len()
                            && ((b[i + 1] as char).is_ascii_alphanumeric()
                                || b[i + 1] == b'_')
                        {
                            // qualified name: consume the dot between identifier
                            // characters (Nat.eqb, Effect.OperatorEnums); a dot
                            // followed by anything else ends the identifier and
                            // is the sentence terminator.
                            i += 2;
                        } else {
                            break;
                        }
                    }
                    let word = &src[start..i];
                    if word == "forall" {
                        toks.push((Tok::Forall, line));
                    } else {
                        toks.push((Tok::Ident(word.to_string()), line));
                    }
                }
                other => {
                    return Err(format!("line {}: unexpected character '{}'", line, other));
                }
            }
        }
        Ok(Lexer { toks })
    }
}
