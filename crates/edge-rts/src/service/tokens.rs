use edge_parse::domain::{SourceText, is_space};

/// More parameters than this, including the command, are refused.
const MAX_TOKENS: usize = 16;

/// Collect the parameters from the line into an array of strings
/// (`RAD_CollectParameters`).  Defines are not replaced here.
///
/// A parameter is a word, a text in quotes or an expression in brackets.  In an
/// expression, quotes have no meaning.
pub fn split_tokens(line: &[u8]) -> Result<Vec<String>, &'static str> {
    let mut tokens = Vec::new();
    let mut token: Vec<u8> = Vec::new();
    let mut in_string = false;
    let mut in_expr = 0; // add one for each open bracket.

    let mut at = 0;
    loop {
        // 0 is the end of the line
        let ch = line.get(at).copied().unwrap_or(0);
        at += 1;

        let comment = !in_string && (ch == b';' || (ch == b'/' && line.get(at) == Some(&b'/')));
        let end_of_line = ch == 0 || comment;

        if ch == 0 && in_string {
            return Err("Nonterminated string found.");
        }
        if end_of_line && in_expr > 0 {
            return Err("Nonterminated expression found.");
        }

        // looking for a new token
        if token.is_empty() {
            // end of line ?
            if end_of_line {
                return Ok(tokens);
            }
            match ch {
                _ if is_space(ch) => continue,
                // string ? or expression ?
                b'"' => in_string = true,
                b'(' => in_expr += 1,
                b')' => return Err("Unmatched ')' bracket found"),
                _ => {}
            }
            // begin a new token
            token.push(ch);
            continue;
        }

        let mut end_token = false;
        if ch == b'"' && in_string {
            in_string = false;
            token.push(ch);
            end_token = true;
        } else if ch == b'(' && in_expr > 0 {
            in_expr += 1;
            token.push(ch);
        } else if ch == b')' && in_expr > 0 {
            in_expr -= 1;
            token.push(ch);
            end_token = in_expr == 0;
        } else if in_expr == 0 && !in_string && (end_of_line || is_space(ch)) {
            end_token = true;
        } else {
            token.push(ch);
        }

        if end_token {
            if tokens.len() >= MAX_TOKENS {
                return Err("Too many tokens on line");
            }
            tokens.push(SourceText::decode(&token));
            token.clear();
            // end of line ?
            if end_of_line {
                return Ok(tokens);
            }
        }
    }
}
