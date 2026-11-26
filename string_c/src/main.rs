use std::collections::HashSet;
use std::io::{self, Write};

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

    let mut sentences = Vec::new();
    let mut current_sentence = String::new();

    for c in text.chars() {
        current_sentence.push(c);
        if c == '.' || c == '!' || c == '?' {
            sentences.push(current_sentence.trim().to_string());
            current_sentence.clear();
        }
    }

    let mut unique_words: HashSet<String> = HashSet::new();
    let mut result: Vec<String> = Vec::new();

    for sentence in sentences {
        if sentence.ends_with('?') {
            let words: Vec<&str> = sentence
                .split(|c: char| !c.is_alphabetic())
                .filter(|w| !w.is_empty())
                .collect();

            for word in words {
                if word.chars().count() == target_length {
                    let lower_word = word.to_lowercase();
                    if unique_words.insert(lower_word.clone()) {
                        result.push(lower_word);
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