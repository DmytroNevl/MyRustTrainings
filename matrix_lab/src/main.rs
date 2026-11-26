fn main() {

    let matrix_a: Vec<Vec<i64>> = vec![
        vec![15, 42, 8, 12],
        vec![8, 120, 5, 25],
        vec![1, 2, 3, 4],
    ];

    let matrix_b: Vec<Vec<i64>> = vec![
        vec![5, 10, 15, 20],
        vec![2, 50, 8, 10],
        vec![4, 3, 2, 1],
    ];

    if matrix_a.is_empty() || matrix_b.is_empty() {
        eprintln!("Помилка, матриці не можуть бути порожніми");
        return;
    }
    
    let rows = matrix_a.len();
    let cols = matrix_a[0].len();

    if matrix_b.len() != rows || matrix_b[0].len() != cols {
        eprintln!("Помилка, матриці повинні мати однаковий розмір для операції XOR");
        return;
    }

    let mut matrix_c: Vec<Vec<i64>> = vec![vec![0; cols]; rows];

    println!("--- Матриця C (A XOR B) ---");
    for i in 0..rows {
        for j in 0..cols {
            matrix_c[i][j] = matrix_a[i][j] ^ matrix_b[i][j];
            print!("{}\t", matrix_c[i][j]);
        }
        println!();
    }
    println!();

    let mut total_sum: i64 = 0;

    println!("--- Проміжні результати по стовпцях ---");
    for j in 0..cols {
        let mut target_val = matrix_c[0][j];
        
        for i in 1..rows {
            if j % 2 == 0 {
                if matrix_c[i][j] < target_val {
                    target_val = matrix_c[i][j];
                }
            } else {
                if matrix_c[i][j] > target_val {
                    target_val = matrix_c[i][j];
                }
            }
        }

        if j % 2 == 0 {
            println!("Стовпець {} (парний): найменший елемент = {}", j, target_val);
        } else {
            println!("Стовпець {} (непарний): найбільший елемент = {}", j, target_val);
        }
        
        total_sum += target_val;
    }

    println!("\n=============================================");
    println!("Загальна сума: {}", total_sum);
    println!("=============================================");
}