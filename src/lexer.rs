use std::{borrow::Cow, str::Chars};

use phf::{Set, phf_set};

#[derive(Debug, PartialEq, Eq)]
pub enum Keyword {
    Get,
    Where,
    And,
    Or,
    Not,
    Sort,
    By,
    For,
    Every,
    Seconds,
    Minutes,
    Hours,
    Days,
    Months,
    Years,
}

impl Keyword {

    pub fn from_word<'a>(s: &'a str) -> Option<Keyword> {
        // Fast reject: longest keyword is 7 bytes ("seconds", "minutes")
        if s.len() > 7 || !s.is_ascii() {
            return None;
        }

        let mut buf = [0u8; 7];

        for (dst, src) in buf.iter_mut().zip(s.bytes()) {
            *dst = src.to_ascii_lowercase();
        }

        match &buf[..s.len()] {
            b"get" => Some(Self::Get),
            b"where" => Some(Self::Where),
            b"and" => Some(Self::And),
            b"or" => Some(Self::Or),
            b"not" => Some(Self::Not),
            b"sort" => Some(Self::Sort),
            b"by" => Some(Self::By),
            b"for" => Some(Self::For),
            b"every" => Some(Self::Every),
            b"seconds" => Some(Self::Seconds),
            b"minutes" => Some(Self::Minutes),
            b"hours" => Some(Self::Hours),
            b"days" => Some(Self::Days),
            b"months" => Some(Self::Months),
            b"years" => Some(Self::Years),
            _ => None,
        } 
    }

}

#[derive(Debug, PartialEq, Eq)]
pub enum Operator {
    OpenParanthesis,
    ClosingParanthesis,
    Dot,
    Comma,
    BiggerThan,
    BiggerOrEqual,
    LessThan,
    LessOrEqual,
    Dash,
    Equals,
    Percent,
}

#[derive(Debug, PartialEq)]
pub enum TokenKind<'a> {
    Keyword(Keyword),
    Word(Cow<'a, str>),
    Operator(Operator),
    String(Cow<'a, str>),
    Integer(i64),
    Float(f64),
    Eof,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LexerError {
    UnexpectedCharacter(usize),
    UnclosedString,
    ParsingError,
    InvalidFloatingPointNumber(usize),
}

enum NumberVariant {
    Integer(i64),
    Float(f64),
}

const MQL_OPERATORS: Set<char> = phf_set! {
    '.',
    '(',
    ')',
    '-',
    '>',
    '<',
    '=',
    ',',
    '%',
};

pub struct Lexer<'a> {
    input: &'a str,
    chars: Chars<'a>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Result<Self, LexerError> {
        Ok(Self {
            input,
            chars: input.chars(),
        })
    }

    pub fn tokenize(&mut self) -> Result<TokenKind<'a>, LexerError> {
        while let Some(ch) = self.peek() {
            // If the character is empty space then skip it.
            if ch.is_ascii_whitespace() {
                self.advance();
                continue;
            }

            let token = match ch {
                '.' | '(' | ')' | '=' | ',' | '%' => self.parse_operator(ch)?,
                '>' | '<' => self.parse_less_or_bigger_than_operator(ch)?,
                '-' => self.parse_dash_operator_or_number()?,
                '"' | '\'' => self.parse_string(ch)?,
                '0'..='9' => self.parse_number_token()?,
                'a'..='z' | 'A'..='Z' => self.parse_word_or_keyword(),
                _ => {
                    self.advance();
                    return Err(LexerError::UnexpectedCharacter(self.pos() - 1))
                },
            };

            return Ok(token);
        }

        // Return Eof token at the end to indicate the end of token generation.
        Ok(TokenKind::Eof)
    }

    fn parse_word_or_keyword(&mut self) -> TokenKind<'a> {
        let word_start_idx = self.pos();

        while let Some(ch) = self.peek() && (ch.is_alphanumeric() || ch == '_') {
            self.advance();
        }

        let word: &'a str = &self.input[word_start_idx..self.pos()];

        // Check if the word is a keyword or not
        Keyword::from_word(word)
            .map(|keyword| TokenKind::Keyword(keyword))
            .unwrap_or(TokenKind::Word(Cow::from(word)))
    }

    fn parse_operator(&mut self, op_ch: char) -> Result<TokenKind<'a>, LexerError> {
        let token = match op_ch {
            '.' => TokenKind::Operator(Operator::Dot),
            '(' => TokenKind::Operator(Operator::OpenParanthesis),
            ')' => TokenKind::Operator(Operator::ClosingParanthesis),
            '=' => TokenKind::Operator(Operator::Equals),
            '>' => TokenKind::Operator(Operator::BiggerThan),
            ',' => TokenKind::Operator(Operator::Comma),
            '-' => TokenKind::Operator(Operator::Dash),
            '<' => TokenKind::Operator(Operator::LessThan),
            '%' => TokenKind::Operator(Operator::Percent),
            _ => {
                self.advance();
                return Err(LexerError::UnexpectedCharacter(self.pos() - 1));
            }
        };
        self.advance();

        Ok(token)
    }

    fn parse_less_or_bigger_than_operator(&mut self, op_ch: char) -> Result<TokenKind<'a>, LexerError> {
        if let Some('=') = self.peek_next() {
            let op_token = match op_ch {
                '>' => TokenKind::Operator(Operator::BiggerOrEqual),
                '<' => TokenKind::Operator(Operator::LessOrEqual),
                _ => {
                    self.advance();
                    return Err(LexerError::UnexpectedCharacter(self.pos() - 1));
                }
            };

            self.advance();
            self.advance();

            Ok(op_token)
        } else {
            let op_token = match op_ch {
                '>' => TokenKind::Operator(Operator::BiggerThan),
                '<' => TokenKind::Operator(Operator::LessThan),
                _ => {
                    self.advance();
                    return Err(LexerError::UnexpectedCharacter(self.pos() - 1));
                }
            };
            self.advance();

            Ok(op_token)
        }
    }

    fn parse_string(&mut self, string_ch: char) -> Result<TokenKind<'a>, LexerError> {
        //  Move to the next character after ' or " char.
        self.advance();

        let string_start_idx = self.pos();
        let mut string_closed = false;

        while let Some(peek_ch) = self.peek() {
            if peek_ch == string_ch {
                string_closed = true;
                self.advance();

                break;
            }
            self.advance();
        }

        if string_closed {
            let string: &'a str = &self.input[string_start_idx..self.pos() - 1];
            return Ok(TokenKind::String(Cow::from(string)));
        } else {
            self.advance();
            return Err(LexerError::UnclosedString);
        }
    }

    fn parse_dash_operator_or_number(&mut self) -> Result<TokenKind<'a>, LexerError> {
        if let Some(ch) = self.peek_next()
            && ch >= '0'
            && ch <= '9'
        {
            //The current character is "-" so we should skip it to parse the number.
            self.advance();

            self.parse_number_variant().map(|variant| match variant {
                NumberVariant::Integer(int) => TokenKind::Integer(-int),
                NumberVariant::Float(double) => TokenKind::Float(-double),
            })
        } else {
            self.advance();
            Ok(TokenKind::Operator(Operator::Dash))
        }
    }

    fn parse_number_token(&mut self) -> Result<TokenKind<'a>, LexerError> {
        self.parse_number_variant().map(|variant| match variant {
            NumberVariant::Integer(int) => TokenKind::Integer(int),
            NumberVariant::Float(double) => TokenKind::Float(double),
        })
    }

    fn parse_number_variant(&mut self) -> Result<NumberVariant, LexerError> {
        let number_start_idx = self.pos();
        let mut floating_point_number = false;

        while let Some(ch) = self.peek() && !ch.is_ascii_whitespace()
        {
            if ch == '.' && floating_point_number {
                self.advance();
                return Err(LexerError::InvalidFloatingPointNumber(self.pos() - 1));
            }

            if ch == '.' {
                floating_point_number = true;
                self.advance();

                continue;
            }

            if MQL_OPERATORS.contains(&ch) {
                break;
            }

            if ch >= '0' && ch <= '9' {
                self.advance();
            } else {
                self.advance();
                return Err(LexerError::UnexpectedCharacter(self.pos() - 1));
            }
        }

        let num_str: &'a str = &self.input[number_start_idx..self.pos()];

        if floating_point_number {
            num_str
                .parse()
                .map(|num| NumberVariant::Float(num))
                .map_err(|_| LexerError::ParsingError)
        } else {
            num_str
                .parse()
                .map(|num| NumberVariant::Integer(num))
                .map_err(|_| LexerError::ParsingError)
        }
    }

    fn eat_while(&mut self, predicate: impl FnMut(char) -> bool) {

    }

    #[inline]
    fn input_len(&self) -> usize {
        self.input.len()
    }

    #[inline]
    fn pos(&self) -> usize {
        self.input.len() - self.chars.as_str().len()
    }

    #[inline]
    fn peek(&self) -> Option<char> {
        self.chars.clone().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut iter = self.chars.clone();
        iter.next();

        iter.next()
    }

    #[inline]
    fn advance(&mut self) -> Option<char> {
        self.chars.next()
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<TokenKind<'a>, LexerError>;

    fn next(&mut self) -> Option<Self::Item> {
        let token_result = self.tokenize();

        if let Ok(TokenKind::Eof) = token_result {
            None
        } else {
            Some(token_result)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_input() {
        let query = "";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(TokenKind::Eof, result);
    }

    #[test]
    fn test_empty_input_with_spaces() {
        let query = "   ";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(TokenKind::Eof, result);
    }

    #[test]
    fn test_parse_string_with_double_quotes() {
        let query = "\"hello world\"";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(
            TokenKind::String(Cow::from("hello world")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parse_string_with_single_quotes() {
        let query = "'hello\nworld'";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(
            TokenKind::String(Cow::from("hello\nworld")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parse_positive_integer() {
        let query = "123";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Integer(123), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parse_negative_integer() {
        let query = "-123";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Integer(-123), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parsing_failure_positive_integer_due_to_invalid_character() {
        let query = "12a3";
        let mut lexer = Lexer::new(query).unwrap();

        let error = lexer.tokenize().err().unwrap();

        assert_eq!(LexerError::UnexpectedCharacter(2), error);
    }

    #[test]
    fn test_parsing_failure_negative_integer_due_to_invalid_character() {
        let query = "-12a3";
        let mut lexer = Lexer::new(query).unwrap();

        let error = lexer.tokenize().err().unwrap();

        assert_eq!(LexerError::UnexpectedCharacter(3), error);
    }

    #[test]
    fn test_invalid_floating_point_number_parsing() {
        let query = "123.4.56";
        let mut lexer = Lexer::new(query).unwrap();

        let error = lexer.tokenize().err().unwrap();

        assert_eq!(LexerError::InvalidFloatingPointNumber(5), error);
    }

    #[test]
    fn test_parse_positive_floating_point_number() {
        let query = "123.456";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Float(123.456), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parsing_failure_floating_point_number_due_to_invalid_character() {
        let query = "12.1a3";
        let mut lexer = Lexer::new(query).unwrap();

        let error = lexer.tokenize().err().unwrap();

        assert_eq!(LexerError::UnexpectedCharacter(4), error);
    }

    #[test]
    fn test_parsing_failure_negative_floating_point_number_due_to_invalid_character() {
        let query = "-12.1a3";
        let mut lexer = Lexer::new(query).unwrap();

        let error = lexer.tokenize().err().unwrap();

        assert_eq!(LexerError::UnexpectedCharacter(5), error);
    }

    #[test]
    fn test_parse_negative_floating_point_number() {
        let query = "-123.456";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Float(-123.456), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parse_string_with_double_and_single_quotes() {
        let query = "'hello world' \"hello world\"";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(
            TokenKind::String(Cow::from("hello world")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::String(Cow::from("hello world")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_keyword_followed_by_word_and_newline_characters() {
        let query = "GET\ncpu\n";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cpu")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_multiple_keywords() {
        let query = "GET where and not";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Keyword(Keyword::Where),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::And), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Not), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_multiple_keywords_with_spaces() {
        let query = "    GET    where and  not    ";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Keyword(Keyword::Where),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::And), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Not), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_keyword_followed_by_word() {
        let query = "GET cpu";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cpu")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parse_get_with_namespace_fields() {
        let query = "GET cpu(usage, name, cores.id)";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cpu")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::OpenParanthesis),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("usage")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Comma),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("name")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Comma),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("cores")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Dot),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Word(Cow::from("id")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::ClosingParanthesis),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_parser_get_with_fields_and_keywords() {
        let query = "GET cpu(usage, name, cores.id) WHERE usage > 90 AND name = 'blabla' OR ratio <= 60.5% SORT BY id FOR EVERY 10 SECONDS";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cpu")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::OpenParanthesis),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("usage")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Comma),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("name")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Comma),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("cores")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Dot),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Word(Cow::from("id")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::ClosingParanthesis),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Keyword(Keyword::Where),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Word(Cow::from("usage")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::BiggerThan),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Integer(90), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::And), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Word(Cow::from("name")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::Equals),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::String(Cow::from("blabla")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::Or), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Word(Cow::from("ratio")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(
            TokenKind::Operator(Operator::LessOrEqual),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Float(60.5), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::Percent),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::Sort), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::By), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("id")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::For), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Keyword(Keyword::Every),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Integer(10), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Keyword(Keyword::Seconds),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_iterator() {
        let mut lexer = Lexer::new("123.456").unwrap();

        assert_eq!(lexer.next(), Some(Ok(TokenKind::Float(123.456))));
        assert_eq!(lexer.next(), None);
        assert_eq!(lexer.next(), None); // verify fused behavior at EOF
    }


    // ----- MACRO BASED TESTS -----
    macro_rules! keyword_tests {
    ($($name:ident: $txt:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let query = $txt;
                let mut lexer = Lexer::new(query).unwrap();

                assert_eq!(TokenKind::Keyword($expected), lexer.tokenize().unwrap());
                assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
            }
        )*
    };
}

    macro_rules! operator_tests {
    ($($name:ident: $txt:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let query = $txt;
                let mut lexer = Lexer::new(query).unwrap();

                assert_eq!(TokenKind::Operator($expected), lexer.tokenize().unwrap());
                assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
            }
        )*
    };
}

    keyword_tests! {
        test_keyword_parsing_get: "get" => Keyword::Get,
        test_keyword_parsing_where: "where" => Keyword::Where,
        test_keyword_parsing_and: "and" => Keyword::And,
        test_keyword_parsing_or: "or" => Keyword::Or,
        test_keyword_parsing_not: "not" => Keyword::Not,
        test_keyword_parsing_sort: "sort" => Keyword::Sort,
        test_keyword_parsing_by: "by" => Keyword::By,
        test_keyword_parsing_for: "for" => Keyword::For,
        test_keyword_parsing_every: "every" => Keyword::Every,
        test_keyword_parsing_seconds: "seconds" => Keyword::Seconds,
        test_keyword_parsing_minutes: "minutes" => Keyword::Minutes,
        test_keyword_parsing_hours: "hours" => Keyword::Hours,
        test_keyword_parsing_days: "days" => Keyword::Days,
        test_keyword_parsing_months: "months" => Keyword::Months,
        test_keyword_parsing_years: "years" => Keyword::Years
    }

    operator_tests! {
        test_operator_parsing_equals: "=" => Operator::Equals,
        test_operator_parsing_bigger_than: ">" => Operator::BiggerThan,
        test_operator_parsing_less_than: "<" => Operator::LessThan,
        test_operator_parsing_open_paranthesis: "(" => Operator::OpenParanthesis,
        test_operator_parsing_closing_paranthesis: ")" => Operator::ClosingParanthesis,
        test_operator_parsing_dot: "." => Operator::Dot,
        test_operator_parsing_dash: "-" => Operator::Dash,
        test_operator_parsing_percent: "%" => Operator::Percent,
        test_operator_parsing_less_or_equal: "<=" => Operator::LessOrEqual,
        test_operator_parsing_bigger_or_equal: ">=" => Operator::BiggerOrEqual,
    }
}
