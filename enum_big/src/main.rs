use std::fmt;

#[derive(Debug)]
enum GiftError {
    InvalidRange(f64, f64),
    NoCandiesFound,
    EmptyGift,
}

impl fmt::Display for GiftError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GiftError::InvalidRange(min, max) => {
                write!(f, "Помилка діапазону: мінімум ({}) не може бути більшим за максимум ({})", min, max)
            }
            GiftError::NoCandiesFound => write!(f, "За заданими критеріями цукерок не знайдено."),
            GiftError::EmptyGift => write!(f, "Подарунок порожній!"),
        }
    }
}

#[derive(Debug, Clone)]
struct ChocolateCandy {
    name: String,
    weight_grams: f64,
    cocoa_percentage: f64,
}

#[derive(Debug, Clone)]
struct Caramel {
     name: String,
     weight_grams: f64,
     has_chocolate_glaze: bool,
}

#[derive(Debug, Clone)]
struct Lollipop {
     name: String,
     weight_grams: f64,
}

#[derive(Debug, Clone)]
enum Sweet {
    Chocolate(ChocolateCandy),
    Caramel(Caramel),
    Lollipop(Lollipop),
}

impl Sweet {
    fn name(&self) -> &str {
        match self {
            Sweet::Chocolate(c) => &c.name,
            Sweet::Caramel(c) => &c.name,
            Sweet::Lollipop(l) => &l.name,
        }
    }

    fn weight(&self) -> f64 {
        match self {
            Sweet::Chocolate(c) => c.weight_grams,
            Sweet::Caramel(c) => c.weight_grams,
            Sweet::Lollipop(l) => l.weight_grams,
        }
    }

    fn chocolate_content(&self) -> f64 {
        match self {
            Sweet::Chocolate(c) => c.cocoa_percentage,
            Sweet::Caramel(c) => if c.has_chocolate_glaze { 10.0 } else { 0.0 },
            Sweet::Lollipop(_) => 0.0,
        }
    }
}

#[derive(Debug)]
struct Gift {
     sweets: Vec<Sweet>,
}

impl Gift {
    fn new() -> Self {
        Gift { sweets: Vec::new() }
    }

    fn add_sweet(&mut self, sweet: Sweet) {
        self.sweets.push(sweet);
    }

    fn total_weight(&self) -> Result<f64, GiftError> {
        if self.sweets.is_empty() {
            return Err(GiftError::EmptyGift);
        }
        
        let total: f64 = self.sweets.iter().map(|s| s.weight()).sum();
        Ok(total)
    }

    fn sort_by_weight(&mut self) -> Result<(), GiftError> {
        if self.sweets.is_empty() {
            return Err(GiftError::EmptyGift);
        }

        self.sweets.sort_by(|a, b| a.weight().partial_cmp(&b.weight()).unwrap());
        Ok(())
    }

    fn find_by_chocolate(&self, min: f64, max: f64) -> Result<Vec<&Sweet>, GiftError> {
        if min > max {
            return Err(GiftError::InvalidRange(min, max));
        }

        if self.sweets.is_empty() {
            return Err(GiftError::EmptyGift);
        }

        let found: Vec<&Sweet> = self.sweets
            .iter()
            .filter(|s| {
                let content = s.chocolate_content();
                content >= min && content <= max
            })
            .collect();

        if found.is_empty() {
            Err(GiftError::NoCandiesFound)
        } else {
            Ok(found)
        }
    }
}

fn main() {
    let mut my_gift = Gift::new();

    let roshen_dark = ChocolateCandy {
        name: String::from("Roshen Dark 80%"),
        weight_grams: 15.0,
        cocoa_percentage: 80.0,
    };

    let korivka = Caramel {
        name: String::from("Корівка"),
        weight_grams: 12.5,
        has_chocolate_glaze: false,
    };

    let romashka = Caramel {
        name: String::from("Ромашка"),
        weight_grams: 14.0,
        has_chocolate_glaze: true,
    };

    let chupa_chups = Lollipop {
        name: String::from("Chupa Chups"),
        weight_grams: 20.0,
    };

    my_gift.add_sweet(Sweet::Chocolate(roshen_dark));
    my_gift.add_sweet(Sweet::Caramel(korivka));
    my_gift.add_sweet(Sweet::Caramel(romashka));
    my_gift.add_sweet(Sweet::Lollipop(chupa_chups));

    println!("ПОДАРУНОК ЗІБРАНО");

    match my_gift.total_weight() {
        Ok(weight) => println!("Загальна вага подарунка: {} грам", weight),
        Err(e) => eprintln!("Помилка обчислення ваги: {}", e),
    }

    println!("\nСОРТУВАННЯ ЗА ВАГОЮ");
    if let Err(e) = my_gift.sort_by_weight() {
        eprintln!("Помилка сортування: {}", e);
    } else {
        for sweet in &my_gift.sweets {
            println!("Цукерка: {:<15} | Вага: {} г", sweet.name(), sweet.weight());
        }
    }

    let min_choc = 5.0;
    let max_choc = 20.0;
    println!("\nПОШУК (Шоколад від {}% до {}%)", min_choc, max_choc);
    
    match my_gift.find_by_chocolate(min_choc, max_choc) {
        Ok(found_sweets) => {
            println!("Знайдено цукерок: {}", found_sweets.len());
            for s in found_sweets {
                println!("- {} (Вміст шоколаду: {}%)", s.name(), s.chocolate_content());
            }
        }
        Err(e) => eprintln!("Помилка пошуку: {}", e),
    }

    println!("\nТЕСТ ОБРОБКИ ПОМИЛОК");
    if let Err(e) = my_gift.find_by_chocolate(50.0, 10.0) {
        eprintln!("Перехоплено помилку: {}", e);
    }
}