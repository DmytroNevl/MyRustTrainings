use std::collections::HashSet;
use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Letter {
    value: char,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PunctuationMark {
    value: char,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Word {
    letters: Vec<Letter>,
}

impl Word {
    fn to_string(&self) -> String {
        self.letters.iter().map(|l| l.value).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
enum SentenceElement {
    WordElement(Word),
    PunctuationElement(PunctuationMark),
}

#[derive(Debug, Clone, PartialEq)]
struct Sentence {
    elements: Vec<SentenceElement>,
}

impl Sentence {
    fn is_question(&self) -> bool {
        if let Some(SentenceElement::PunctuationElement(p)) = self.elements.last() {
            return p.value == '?';
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Text {
    sentences: Vec<Sentence>,
}

impl Text {
    fn parse(input: &str) -> Self {
        let mut sentences = Vec::new();
        let mut current_sentence = Vec::new();
        let mut current_word_letters = Vec::new();

        for c in input.chars() {
            if c.is_alphabetic() {
                current_word_letters.push(Letter { value: c });
            } else {
                if !current_word_letters.is_empty() {
                    current_sentence.push(SentenceElement::WordElement(Word {
                        letters: current_word_letters.clone(),
                    }));
                    current_word_letters.clear();
                }

                if !c.is_whitespace() {
                    current_sentence.push(SentenceElement::PunctuationElement(PunctuationMark { value: c }));

                    if c == '.' || c == '!' || c == '?' {
                        sentences.push(Sentence { elements: current_sentence.clone() });
                        current_sentence.clear();
                    }
                }
            }
        }

        if !current_word_letters.is_empty() {
            current_sentence.push(SentenceElement::WordElement(Word { letters: current_word_letters }));
        }
        if !current_sentence.is_empty() {
            sentences.push(Sentence { elements: current_sentence });
        }

        Text { sentences }
    }
}

fn main() {
    print!("Введіть текст: ");
    io::stdout().flush().unwrap();
    
    let mut text = String::new();
    io::stdin()
        .read_line(&mut text)
        .expect("Не вдалося прочитати рядок");

    print!("Введіть шукану довжину слова: ");
    io::stdout().flush().unwrap();

    let mut length_input = String::new();
    io::stdin()
        .read_line(&mut length_input)
        .expect("Не вдалося прочитати число");

    let target_length: usize = match length_input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Помилка: введіть коректне ціле число.");
            return;
        }
    };

    if text.trim().is_empty() {
        eprintln!("Помилка: заданий текст порожній.");
        return;
    }

    if target_length == 0 {
        eprintln!("Помилка: довжина слова не може бути нульовою.");
        return;
    }


    let cleaned_text = text.split_whitespace().collect::<Vec<&str>>().join(" ");

    let parsed_text = Text::parse(&cleaned_text);

    let mut unique_words: HashSet<String> = HashSet::new();
    let mut result: Vec<String> = Vec::new();

    for sentence in parsed_text.sentences {
        if sentence.is_question() {
            for element in sentence.elements {
                if let SentenceElement::WordElement(word) = element {
                    if word.letters.len() == target_length {
                        let lower_word = word.to_string().to_lowercase();
                        if unique_words.insert(lower_word.clone()) {
                            result.push(lower_word);
                        }
                    }
                }
            }
        }
    }

    println!("\nРезультат пошуку:");
    if result.is_empty() {
        println!("Слів довжиною {} у питальних реченнях не знайдено.", target_length);
    } else {
        println!("{:?}", result);
    }
}