use std::cmp::Ordering;


#[derive(Debug, Clone, PartialEq)]
struct Student {
    name: String,
    age: u32,
    gpa: f64,
    record_book_id: u32,
    has_scholarship: bool,
}

fn main() {
    let mut students = vec![
        Student { name: "Олексій".to_string(), age: 20, gpa: 4.5, record_book_id: 5409, has_scholarship: true },
        Student { name: "Марія".to_string(), age: 19, gpa: 5.0, record_book_id: 5410, has_scholarship: true },
        Student { name: "Олексій".to_string(), age: 21, gpa: 4.8, record_book_id: 5411, has_scholarship: true },
        Student { name: "Іван".to_string(), age: 20, gpa: 3.9, record_book_id: 5412, has_scholarship: false },
        Student { name: "Марія".to_string(), age: 19, gpa: 4.2, record_book_id: 5413, has_scholarship: false },
    ];

    students.sort_by(|a, b| {
        let name_order = a.name.cmp(&b.name);
        
        if name_order == Ordering::Equal {
            b.gpa.partial_cmp(&a.gpa).unwrap_or(Ordering::Equal)
        } else {
            name_order
        }
    });

    println!("Відсортований список студентів");
    for s in &students {
        println!("{:?}", s);
    }

    let target = Student { 
        name: "Марія".to_string(), 
        age: 19, 
        gpa: 5.0, 
        record_book_id: 5410, 
        has_scholarship: true 
    };

    println!("\nШукаємо студента: {:?}", target);

    let found = students.iter().find(|&s| s == &target);

    match found {
        Some(s) => println!("Результат: Студента знайдено! Конкретні дані: {:?}", s),
        None => println!("Результат: Такого студента в списку немає."),
    }
}