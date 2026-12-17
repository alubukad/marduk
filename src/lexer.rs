use phf::{Set, phf_set};

#[derive(Debug, PartialEq, Eq)]
enum Keyword {
    Get,
    Where,
    And,
    Or,
    Not,
    Sort,
    By,
    For,
    Every,
}

#[derive(Debug, PartialEq, Eq)]
enum Operator {
    OpenParanthesis,
    ClosingParanthesis,
    Dot,
    Comma,
    BiggerThan,
    BiggerOrEqual,
    LessThan,
    LessOrEqual,
    Equals,
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Keyword(Keyword),
    Word(String),
    Operator(Operator),
    Eof,
}

#[derive(Debug)]
enum LexerError {
    UnexpectedCharacter(usize),
}

const MQL_OPERATORS: Set<&'static str> = phf_set! {
    ".",
    "(",
    ")",
    ">",
    "<",
    "=",
    ","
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
                '.' | '(' | ')' | '>' | '<' | '=' | ',' => self.parse_operator()?,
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
            && !MQL_OPERATORS.contains(&self.chars[self.offset].to_string())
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
            '<' => Token::Operator(Operator::LessThan),
            //TODO: Add LessOrEqual and BiggerOrEqual operators
            _ => return Err(LexerError::UnexpectedCharacter(self.offset)),
        };

        self.offset += 1;

        Ok(token)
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
    }

    operator_tests! {
        test_operator_parsing_equals: "=" => Operator::Equals,
        test_operator_parsing_bigger_than: ">" => Operator::BiggerThan,
        test_operator_parsing_less_than: "<" => Operator::LessThan,
        test_operator_parsing_open_paranthesis: "(" => Operator::OpenParanthesis,
        test_operator_parsing_closing_paranthesis: ")" => Operator::ClosingParanthesis,
        test_operator_parsing_dot: "." => Operator::Dot,
    }
}
