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
    Integer(i32),
    Double(f32),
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
    Integer(i32),
    Double(f32),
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
    skipped_chars: Vec<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Result<Self, LexerError> {

        Ok(Self {
            input,
            chars: input.chars(),
            skipped_chars: vec![' ', '\n'],
        })
    }

    pub fn tokenize(&mut self) -> Result<TokenKind<'a>, LexerError> {
        while self.pos() < self.input_len() {
            let ch = self.peek().unwrap();
            // If the character is empty space then skip it.
            if ch == ' ' || ch == '\n' {
                self.advance();
                continue;
            }

            let token = match self.peek().unwrap() {
                '.' | '(' | ')' | '=' | ',' | '%' => self.parse_operator()?,
                '>' | '<' => self.parse_less_or_bigger_than_operator()?,
                '-' => self.parse_dash_operator_or_number()?,
                '"' | '\'' => self.parse_string()?,
                '0'..='9' => self.parse_number_token()?,
                'a'..='z' | 'A'..='Z' => self.parse_word_or_keyword(),
                _ => return Err(LexerError::UnexpectedCharacter(self.pos())),
            };

            return Ok(token);
        }

        // Return Eof token at the end to indicate the end of token generation.
        Ok(TokenKind::Eof)
    }

    #[inline]
    fn input_len(&self) -> usize {
        self.input.len()
    }

    #[inline]
    fn pos(&self) -> usize {
        self.input.len() - self.chars.as_str().len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.clone().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut iter = self.chars.clone();
        iter.next();

        iter.next()
    }

    fn advance(&mut self) -> Option<char> {
        self.chars.next()
    }

    fn parse_word_or_keyword(&mut self) -> TokenKind<'a> {
        let word_start_idx = self.pos();

        while self.pos() < self.input_len()
            && !MQL_OPERATORS.contains(&self.peek().unwrap())
            && !self.skipped_chars.contains(&self.peek().unwrap())
        {
            self.advance();
        }

        let word: &'a str = &self.input[word_start_idx..self.pos()];

        // Check if the word is a keyword or not
        let token = match word.to_lowercase().as_str() {
            "get" => TokenKind::Keyword(Keyword::Get),
            "where" => TokenKind::Keyword(Keyword::Where),
            "and" => TokenKind::Keyword(Keyword::And),
            "or" => TokenKind::Keyword(Keyword::Or),
            "not" => TokenKind::Keyword(Keyword::Not),
            "sort" => TokenKind::Keyword(Keyword::Sort),
            "by" => TokenKind::Keyword(Keyword::By),
            "for" => TokenKind::Keyword(Keyword::For),
            "every" => TokenKind::Keyword(Keyword::Every),
            "seconds" => TokenKind::Keyword(Keyword::Seconds),
            "minutes" => TokenKind::Keyword(Keyword::Minutes),
            "hours" => TokenKind::Keyword(Keyword::Hours),
            "days" => TokenKind::Keyword(Keyword::Days),
            "months" => TokenKind::Keyword(Keyword::Months),
            "years" => TokenKind::Keyword(Keyword::Years),
            _ => TokenKind::Word(Cow::from(word)),
        };

        token
    }

    fn parse_operator(&mut self) -> Result<TokenKind<'a>, LexerError> {
        let token = match self.peek().unwrap() {
            '.' => TokenKind::Operator(Operator::Dot),
            '(' => TokenKind::Operator(Operator::OpenParanthesis),
            ')' => TokenKind::Operator(Operator::ClosingParanthesis),
            '=' => TokenKind::Operator(Operator::Equals),
            '>' => TokenKind::Operator(Operator::BiggerThan),
            ',' => TokenKind::Operator(Operator::Comma),
            '-' => TokenKind::Operator(Operator::Dash),
            '<' => TokenKind::Operator(Operator::LessThan),
            '%' => TokenKind::Operator(Operator::Percent),
            _ => return Err(LexerError::UnexpectedCharacter(self.pos())),
        };

        self.advance();

        Ok(token)
    }

    fn parse_less_or_bigger_than_operator(&mut self) -> Result<TokenKind<'a>, LexerError> {
        let op_ch = self.peek().unwrap();

        if self.pos() < self.input_len() - 1 && self.peek_next().unwrap() == '=' {
            let op_token = match op_ch {
                '>' => TokenKind::Operator(Operator::BiggerOrEqual),
                '<' => TokenKind::Operator(Operator::LessOrEqual),
                _ => return Err(LexerError::UnexpectedCharacter(self.pos())),
            };

            self.advance();
            self.advance();

            Ok(op_token)
        } else {
            let op_token = match op_ch {
                '>' => TokenKind::Operator(Operator::BiggerThan),
                '<' => TokenKind::Operator(Operator::LessThan),
                _ => return Err(LexerError::UnexpectedCharacter(self.pos())),
            };
            self.advance();

            Ok(op_token)
        }
    }

    fn parse_string(&mut self) -> Result<TokenKind<'a>, LexerError> {
        let string_ch = self.advance().unwrap();
        let string_start_idx = self.pos();
        let mut string_closed = false;

        while self.pos() < self.input_len() {
            if self.peek().unwrap() == string_ch {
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
            return Err(LexerError::UnclosedString);
        }
    }

    fn parse_dash_operator_or_number(&mut self) -> Result<TokenKind<'a>, LexerError> {
        if self.pos() < self.input_len() - 1
            && self.peek_next().unwrap() >= '0'
            && self.peek_next().unwrap() <= '9'
        {
            //The current character is "-" so we should skip it to parse the number.
            self.advance();

            self.parse_number_variant().map(|variant| match variant {
                NumberVariant::Integer(int) => TokenKind::Integer(-int),
                NumberVariant::Double(double) => TokenKind::Double(-double),
            })
        } else {
            self.advance();
            Ok(TokenKind::Operator(Operator::Dash))
        }
    }

    fn parse_number_token(&mut self) -> Result<TokenKind<'a>, LexerError> {
        self.parse_number_variant().map(|variant| match variant {
            NumberVariant::Integer(int) => TokenKind::Integer(int),
            NumberVariant::Double(double) => TokenKind::Double(double),
        })
    }

    fn parse_number_variant(&mut self) -> Result<NumberVariant, LexerError> {
        let number_start_idx = self.pos();
        let mut floating_point_number = false;

        while self.pos() < self.input_len() && !self.skipped_chars.contains(&self.peek().unwrap())
        {
            let ch = self.peek().unwrap();

            if ch == '.' && floating_point_number {
                return Err(LexerError::InvalidFloatingPointNumber(self.pos()));
            }

            if ch == '.' {
                floating_point_number = true;
                self.advance();

                continue;
            }

            if MQL_OPERATORS.contains(&self.peek().unwrap()) {
                break;
            }

            if ch >= '0' && ch <= '9' {
                self.advance();
            } else {
                return Err(LexerError::UnexpectedCharacter(self.pos()));
            }
        }

        let num_str: &'a str = &self.input[number_start_idx..self.pos()];

        if floating_point_number {
            num_str
                .parse()
                .map(|num| NumberVariant::Double(num))
                .map_err(|_| LexerError::ParsingError)
        } else {
            num_str
                .parse()
                .map(|num| NumberVariant::Integer(num))
                .map_err(|_| LexerError::ParsingError)
        }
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

        assert_eq!(TokenKind::Double(123.456), lexer.tokenize().unwrap());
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

        assert_eq!(TokenKind::Double(-123.456), lexer.tokenize().unwrap());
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
        assert_eq!(TokenKind::Keyword(Keyword::Where), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::And), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Not), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_multiple_keywords_with_spaces() {
        let query = "    GET    where and  not    ";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(TokenKind::Keyword(Keyword::Get), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Where), lexer.tokenize().unwrap());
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
        assert_eq!(TokenKind::Word(Cow::from("usage")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Comma), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("name")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Comma), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cores")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Dot), lexer.tokenize().unwrap());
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
        assert_eq!(TokenKind::Word(Cow::from("usage")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Comma), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("name")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Comma), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("cores")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Dot), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("id")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::ClosingParanthesis),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::Where), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("usage")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::BiggerThan),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Integer(90), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::And), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("name")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Operator(Operator::Equals), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::String(Cow::from("blabla")),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::Or), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("ratio")), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::LessOrEqual),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Double(60.5), lexer.tokenize().unwrap());
        assert_eq!(
            TokenKind::Operator(Operator::Percent),
            lexer.tokenize().unwrap()
        );
        assert_eq!(TokenKind::Keyword(Keyword::Sort), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::By), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Word(Cow::from("id")), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::For), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Every), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Integer(10), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Keyword(Keyword::Seconds), lexer.tokenize().unwrap());
        assert_eq!(TokenKind::Eof, lexer.tokenize().unwrap());
    }

    #[test]
    fn test_iterator() {
        let query = "123.456";
        let mut lexer = Lexer::new(query).unwrap();

        assert_eq!(true, lexer.next().is_some());
        assert_eq!(false, lexer.next().is_some());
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
