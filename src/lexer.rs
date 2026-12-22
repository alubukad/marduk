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
pub enum Token {
    Keyword(Keyword),
    Word(String),
    Operator(Operator),
    String(String),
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

pub struct Lexer {
    chars: Vec<char>,
    text_len: usize,
    offset: usize,
    skipped_chars: Vec<char>,
}

impl Lexer {
    pub fn new(text: &'static str) -> Result<Self, LexerError> {
        let chars = text.chars().into_iter().collect();

        Ok(Self {
            chars,
            text_len: text.len(),
            offset: 0,
            skipped_chars: vec![' ', '\n'],
        })
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = Vec::with_capacity(10);

        while self.offset < self.text_len {
            let ch = self.chars[self.offset];
            // If the character is empty space then skip it.
            if ch == ' ' || ch == '\n' {
                self.offset += 1;
                continue;
            }

            let token = match self.chars[self.offset] {
                '.' | '(' | ')' | '=' | ',' | '%' => self.parse_operator()?,
                '>' | '<' => self.parse_less_or_bigger_than_operator()?,
                '-' => self.parse_dash_operator_or_number()?,
                '"' | '\'' => self.parse_string()?,
                '0'..='9' => self.parse_number_token()?,
                'a'..='z' | 'A'..='Z' => self.parse_word_or_keyword(),
                _ => return Err(LexerError::UnexpectedCharacter(self.offset)),
            };

            tokens.push(token);
        }

        // Add Eof token at the end to indicate the end of token generation.
        tokens.push(Token::Eof);

        Ok(tokens)
    }

    fn parse_word_or_keyword(&mut self) -> Token {
        let mut word_chs = Vec::with_capacity(20);

        while self.offset < self.text_len
            && !MQL_OPERATORS.contains(&self.chars[self.offset])
            && !self.skipped_chars.contains(&self.chars[self.offset])
        {
            word_chs.push(self.chars[self.offset]);
            self.offset += 1;
        }

        let word: String = word_chs.iter().collect();

        // Check if the word is a keyword or not
        let token = match word.to_lowercase().as_str() {
            "get" => Token::Keyword(Keyword::Get),
            "where" => Token::Keyword(Keyword::Where),
            "and" => Token::Keyword(Keyword::And),
            "or" => Token::Keyword(Keyword::Or),
            "not" => Token::Keyword(Keyword::Not),
            "sort" => Token::Keyword(Keyword::Sort),
            "by" => Token::Keyword(Keyword::By),
            "for" => Token::Keyword(Keyword::For),
            "every" => Token::Keyword(Keyword::Every),
            "seconds" => Token::Keyword(Keyword::Seconds),
            "minutes" => Token::Keyword(Keyword::Minutes),
            "hours" => Token::Keyword(Keyword::Hours),
            "days" => Token::Keyword(Keyword::Days),
            "months" => Token::Keyword(Keyword::Months),
            "years" => Token::Keyword(Keyword::Years),
            _ => Token::Word(word),
        };

        token
    }

    fn parse_operator(&mut self) -> Result<Token, LexerError> {
        let token = match self.chars[self.offset] {
            '.' => Token::Operator(Operator::Dot),
            '(' => Token::Operator(Operator::OpenParanthesis),
            ')' => Token::Operator(Operator::ClosingParanthesis),
            '=' => Token::Operator(Operator::Equals),
            '>' => Token::Operator(Operator::BiggerThan),
            ',' => Token::Operator(Operator::Comma),
            '-' => Token::Operator(Operator::Dash),
            '<' => Token::Operator(Operator::LessThan),
            '%' => Token::Operator(Operator::Percent),
            //TODO: Add LessOrEqual and BiggerOrEqual operators
            _ => return Err(LexerError::UnexpectedCharacter(self.offset)),
        };

        self.offset += 1;

        Ok(token)
    }

    fn parse_less_or_bigger_than_operator(&mut self) -> Result<Token, LexerError> {
        let op_ch = self.chars[self.offset];

        if self.offset < self.text_len - 1 && self.chars[self.offset + 1] == '=' {
            let op_token = match op_ch {
                '>' => Token::Operator(Operator::BiggerOrEqual),
                '<' => Token::Operator(Operator::LessOrEqual),
                _ => return Err(LexerError::UnexpectedCharacter(self.offset)),
            };

            self.offset += 2;

            Ok(op_token)
        } else {
            let op_token = match op_ch {
                '>' => Token::Operator(Operator::BiggerThan),
                '<' => Token::Operator(Operator::LessThan),
                _ => return Err(LexerError::UnexpectedCharacter(self.offset)),
            };
            self.offset += 1;

            Ok(op_token)
        }
    }

    fn parse_string(&mut self) -> Result<Token, LexerError> {
        let string_ch = self.chars[self.offset];
        //The first character we will read is either " or ' so skip it.
        self.offset += 1;
        let mut string_chs = Vec::with_capacity(30);
        let mut string_closed = false;

        while self.offset < self.text_len {
            if self.chars[self.offset] == string_ch {
                string_closed = true;
                self.offset += 1;

                break;
            }
            string_chs.push(self.chars[self.offset]);

            self.offset += 1;
        }

        if string_closed {
            let string: String = string_chs.iter().collect();
            return Ok(Token::String(string));
        } else {
            return Err(LexerError::UnclosedString);
        }
    }

    fn parse_dash_operator_or_number(&mut self) -> Result<Token, LexerError> {
        if self.offset < self.text_len - 1
            && self.chars[self.offset + 1] >= '0'
            && self.chars[self.offset + 1] <= '9'
        {
            //The current character is "-" so we should skip it to parse the number.
            self.offset += 1;

            self.parse_number_variant().map(|variant| match variant {
                NumberVariant::Integer(int) => Token::Integer(-int),
                NumberVariant::Double(double) => Token::Double(-double),
            })
        } else {
            self.offset += 1;
            Ok(Token::Operator(Operator::Dash))
        }
    }

    fn parse_number_token(&mut self) -> Result<Token, LexerError> {
        self.parse_number_variant().map(|variant| match variant {
            NumberVariant::Integer(int) => Token::Integer(int),
            NumberVariant::Double(double) => Token::Double(double),
        })
    }

    fn parse_number_variant(&mut self) -> Result<NumberVariant, LexerError> {
        let mut number_chs = Vec::with_capacity(10);
        let mut floating_point_number = false;

        while self.offset < self.text_len && !self.skipped_chars.contains(&self.chars[self.offset])
        {
            let ch = self.chars[self.offset];

            if ch == '.' && floating_point_number {
                return Err(LexerError::InvalidFloatingPointNumber(self.offset));
            }

            if ch == '.' {
                floating_point_number = true;
                number_chs.push('.');
                self.offset += 1;

                continue;
            }

            if MQL_OPERATORS.contains(&self.chars[self.offset]) {
                break;
            }

            if ch >= '0' && ch <= '9' {
                number_chs.push(ch);
                self.offset += 1;
            } else {
                return Err(LexerError::UnexpectedCharacter(self.offset));
            }
        }

        let num_str: String = number_chs.iter().collect();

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_input() {
        let query = "";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Eof], result);
    }

    #[test]
    fn test_empty_input_with_spaces() {
        let query = "   ";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Eof], result);
    }

    #[test]
    fn test_parse_string_with_double_quotes() {
        let query = "\"hello world\"";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![Token::String("hello world".to_string()), Token::Eof],
            result
        );
    }

    #[test]
    fn test_parse_string_with_single_quotes() {
        let query = "'hello\nworld'";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![Token::String("hello\nworld".to_string()), Token::Eof],
            result
        );
    }

    #[test]
    fn test_parse_positive_integer() {
        let query = "123";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Integer(123), Token::Eof], result);
    }

    #[test]
    fn test_parse_negative_integer() {
        let query = "-123";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Integer(-123), Token::Eof], result);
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

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Double(123.456), Token::Eof], result);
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

        let result = lexer.tokenize().unwrap();

        assert_eq!(vec![Token::Double(-123.456), Token::Eof], result);
    }

    #[test]
    fn test_parse_string_with_double_and_single_quotes() {
        let query = "'hello world' \"hello world\"";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::String("hello world".to_string()),
                Token::String("hello world".to_string()),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_keyword_followed_by_word_and_newline_characters() {
        let query = "GET\ncpu\n";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Word("cpu".to_string()),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_multiple_keywords() {
        let query = "GET where and not";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Keyword(Keyword::Where),
                Token::Keyword(Keyword::And),
                Token::Keyword(Keyword::Not),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_multiple_keywords_with_spaces() {
        let query = "    GET    where and  not    ";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Keyword(Keyword::Where),
                Token::Keyword(Keyword::And),
                Token::Keyword(Keyword::Not),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_keyword_followed_by_word() {
        let query = "GET cpu";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Word("cpu".to_string()),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_parse_get_with_namespace_fields() {
        let query = "GET cpu(usage, name, cores.id)";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Word("cpu".to_string()),
                Token::Operator(Operator::OpenParanthesis),
                Token::Word("usage".to_string()),
                Token::Operator(Operator::Comma),
                Token::Word("name".to_string()),
                Token::Operator(Operator::Comma),
                Token::Word("cores".to_string()),
                Token::Operator(Operator::Dot),
                Token::Word("id".to_string()),
                Token::Operator(Operator::ClosingParanthesis),
                Token::Eof
            ],
            result
        );
    }

    #[test]
    fn test_parser_get_with_fields_and_keywords() {
        let query = "GET cpu(usage, name, cores.id) WHERE usage > 90 AND name = 'blabla' OR ratio <= 60.5% SORT BY id FOR EVERY 10 SECONDS";
        let mut lexer = Lexer::new(query).unwrap();

        let result = lexer.tokenize().unwrap();

        assert_eq!(
            vec![
                Token::Keyword(Keyword::Get),
                Token::Word("cpu".to_string()),
                Token::Operator(Operator::OpenParanthesis),
                Token::Word("usage".to_string()),
                Token::Operator(Operator::Comma),
                Token::Word("name".to_string()),
                Token::Operator(Operator::Comma),
                Token::Word("cores".to_string()),
                Token::Operator(Operator::Dot),
                Token::Word("id".to_string()),
                Token::Operator(Operator::ClosingParanthesis),
                Token::Keyword(Keyword::Where),
                Token::Word("usage".to_string()),
                Token::Operator(Operator::BiggerThan),
                Token::Integer(90),
                Token::Keyword(Keyword::And),
                Token::Word("name".to_string()),
                Token::Operator(Operator::Equals),
                Token::String("blabla".to_string()),
                Token::Keyword(Keyword::Or),
                Token::Word("ratio".to_string()),
                Token::Operator(Operator::LessOrEqual),
                Token::Double(60.5),
                Token::Operator(Operator::Percent),
                Token::Keyword(Keyword::Sort),
                Token::Keyword(Keyword::By),
                Token::Word("id".to_string()),
                Token::Keyword(Keyword::For),
                Token::Keyword(Keyword::Every),
                Token::Integer(10),
                Token::Keyword(Keyword::Seconds),
                Token::Eof
            ],
            result
        );
    }

    // ----- MACRO BASED TESTS -----
    macro_rules! keyword_tests {
    ($($name:ident: $txt:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let query = $txt;
                let mut lexer = Lexer::new(query).unwrap();

                let result = lexer.tokenize().unwrap();

                assert_eq!(vec![Token::Keyword($expected), Token::Eof], result);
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

                let result = lexer.tokenize().unwrap();

                assert_eq!(vec![Token::Operator($expected), Token::Eof], result);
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
