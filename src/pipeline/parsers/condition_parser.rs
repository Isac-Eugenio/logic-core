use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::condition_error::{
    ConditionError, ConditionKindError, condition_error_from_line,
};
use crate::structure::thread::condition::{Comparison, Condition, ConditionValue};
use crate::structure::var::{
    bool::{BoolCompare, BoolOperator, BoolValue},
    float::FloatValue,
    int::IntValue,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    LParen,
    RParen,
    And,
    Or,
    Not,
    Is,
    Word(String),
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn tokenize(input: &str, src: &SourceLine) -> Result<Vec<Token>, ConditionError> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some(&(idx, ch)) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        if ch == '(' {
            tokens.push(Token::LParen);
            chars.next();
            continue;
        }

        if ch == ')' {
            tokens.push(Token::RParen);
            chars.next();
            continue;
        }

        let start = idx;
        while let Some(&(_, c)) = chars.peek() {
            if c.is_whitespace() || c == '(' || c == ')' {
                break;
            }
            chars.next();
        }
        let end = chars.peek().map(|&(i, _)| i).unwrap_or(input.len());
        let word = &input[start..end];

        let tok = match word.to_ascii_uppercase().as_str() {
            "AND" => Token::And,
            "OR" => Token::Or,
            "NOT" => Token::Not,
            "IS" => Token::Is,
            _ => Token::Word(word.to_string()),
        };
        tokens.push(tok);
    }

    if tokens.is_empty() {
        return Err(condition_error_from_line(
            ConditionKindError::EmptyCondition,
            src,
            "condição vazia",
        ));
    }

    Ok(tokens)
}

fn parse_literal(word: &str, src: &SourceLine) -> Result<ConditionValue, ConditionError> {
    if word.eq_ignore_ascii_case("TRUE") {
        return Ok(ConditionValue::Bool(BoolValue::True));
    }
    if word.eq_ignore_ascii_case("FALSE") {
        return Ok(ConditionValue::Bool(BoolValue::False));
    }

    if word.contains('.') {
        let parsed: f64 = word.parse().map_err(|_| {
            condition_error_from_line(
                ConditionKindError::InvalidValue,
                src,
                format!("valor float inválido na condição: '{word}'"),
            )
        })?;
        return Ok(ConditionValue::Float(FloatValue::new(parsed)));
    }

    let parsed: i64 = word.parse().map_err(|_| {
        condition_error_from_line(
            ConditionKindError::InvalidValue,
            src,
            format!("valor inteiro inválido na condição: '{word}'"),
        )
    })?;
    Ok(ConditionValue::Int(IntValue::new(parsed)))
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    src: &'a SourceLine,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_or(&mut self) -> Result<Condition, ConditionError> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.next();
            if self.peek().is_none() {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando ausente após OR",
                ));
            }
            let rhs = self.parse_and()?;
            lhs = Condition::logic_op(BoolOperator::Or, Some(lhs), rhs).ok_or_else(|| {
                condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando à direita de OR ausente",
                )
            })?;
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Condition, ConditionError> {
        let mut lhs = self.parse_unary()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.next();
            if self.peek().is_none() {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando ausente após AND",
                ));
            }
            let rhs = self.parse_unary()?;
            lhs = Condition::logic_op(BoolOperator::And, Some(lhs), rhs).ok_or_else(|| {
                condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando à direita de AND ausente",
                )
            })?;
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Condition, ConditionError> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.next();
            if self.peek().is_none() {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando ausente após NOT",
                ));
            }
            let inner = self.parse_unary()?;
            return Condition::logic_op(BoolOperator::Not, None, inner).ok_or_else(|| {
                condition_error_from_line(
                    ConditionKindError::MissingOperand,
                    self.src,
                    "operando após NOT ausente",
                )
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Condition, ConditionError> {
        match self.peek() {
            Some(Token::LParen) => {
                self.next();
                let expr = self.parse_or()?;
                match self.next() {
                    Some(Token::RParen) => Ok(expr),
                    _ => Err(condition_error_from_line(
                        ConditionKindError::UnmatchedParenthesis,
                        self.src,
                        "esperado ')' fechando condição",
                    )),
                }
            }
            Some(Token::RParen) => Err(condition_error_from_line(
                ConditionKindError::UnmatchedParenthesis,
                self.src,
                "')' inesperado sem '(' correspondente",
            )),
            Some(Token::Word(_)) => self.parse_comparison(),
            Some(tok) => Err(condition_error_from_line(
                ConditionKindError::UnexpectedToken(format!("{tok:?}")),
                self.src,
                "token inesperado na condição",
            )),
            None => Err(condition_error_from_line(
                ConditionKindError::MissingOperand,
                self.src,
                "condição incompleta",
            )),
        }
    }

    fn parse_comparison(&mut self) -> Result<Condition, ConditionError> {
        let src = self.src.clone();

        let target_name = match self.next() {
            Some(Token::Word(name)) if is_ident(name) => name.clone(),
            Some(Token::Word(other)) => {
                return Err(condition_error_from_line(
                    ConditionKindError::InvalidSyntax,
                    &src,
                    format!("nome de variável inválido na condição: '{other}'"),
                ));
            }
            _ => {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingTarget,
                    self.src,
                    "variável alvo ausente na comparação",
                ));
            }
        };

        match self.peek() {
            Some(Token::Is) => {
                self.next();
            }
            None => {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingComparator,
                    self.src,
                    format!("esperado 'IS' ou 'IS NOT' após '{target_name}'"),
                ));
            }
            _ => {
                return Err(condition_error_from_line(
                    ConditionKindError::InvalidComparator,
                    self.src,
                    format!("comparador inválido após '{target_name}' (esperado IS ou IS NOT)"),
                ));
            }
        }

        let compare = match self.peek() {
            Some(Token::Not) => {
                self.next();
                BoolCompare::NotEqual
            }
            Some(_) => BoolCompare::Equal,
            None => {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingValue,
                    self.src,
                    format!("valor ausente após 'IS' em '{target_name}'"),
                ));
            }
        };

        let val_word = match self.next() {
            Some(Token::Word(w)) => w.as_str(),
            None => {
                return Err(condition_error_from_line(
                    ConditionKindError::MissingValue,
                    self.src,
                    format!("valor ausente na comparação de '{target_name}'"),
                ));
            }
            Some(tok) => {
                return Err(condition_error_from_line(
                    ConditionKindError::InvalidValue,
                    &src,
                    format!("token inválido como valor: '{tok:?}'"),
                ));
            }
        };

        let value = parse_literal(val_word, &src)?;
        Ok(Condition::cmp(Comparison::new(target_name, compare, value)))
    }
}

/// Faz o parse estrutural de uma string de condição usando um `SourceLine` de contexto.
pub fn parse_condition_str(input: &str, src: &SourceLine) -> Result<Condition, ConditionError> {
    let tokens = tokenize(input, src)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        src,
    };
    let expr = parser.parse_or()?;

    if let Some(tok) = parser.peek() {
        return Err(condition_error_from_line(
            ConditionKindError::UnexpectedToken(format!("{tok:?}")),
            src,
            "tokens extras após o fim da condição",
        ));
    }

    Ok(expr)
}

/// Faz o parse estrutural da condição em uma `SourceLine`.
pub fn parse_condition_line(src: &SourceLine) -> Result<Condition, ConditionError> {
    parse_condition_str(line_text(src), src)
}

/// Faz o parse estrutural de várias `SourceLine` de condição.
pub fn parse_condition_lines(lines: &[SourceLine]) -> Result<Vec<Condition>, ConditionError> {
    let mut out = Vec::new();
    for src in lines {
        if line_text(src).is_empty() {
            continue;
        }
        out.push(parse_condition_line(src)?);
    }
    Ok(out)
}
