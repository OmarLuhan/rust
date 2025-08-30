use std::io::{self, Write};

fn main() {
    let name = "luhan";
    println!("{}", name);

    let mut count = 0;
    count += 1; 
    println!("count = {}", count);

    const PI: f32 = 3.1416; 
    println!("PI = {}", PI);

    // Entrada del usuario
    print!("Escriba un número por favor: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error al leer");
    let number: i32 = input.trim().parse().expect("Debe ingresar un número");

    if number % 2 == 0 {
        println!("El número es par");
    } else {
        println!("El número es impar");
    }

    // For reverso
    for i in (1..=10).rev() {
        println!("for: {}", i);
    }

    // While
    while count < 6 {
        println!("count: {}", count);
        count += 1;
    }

    // Función suma
    let result = suma(1, 2);
    println!("suma: {}", result);

    // Factorial
    let factorial = factorial(5);
    println!("factorial de 5 es {}", factorial);

    let shadow=1;
    let shadow=shadow*1;
    println!("shadow: {}",shadow);
    let tuple =(1,'a',"hola");
    println!("primer valor: {} -> segundo valor : {} -> tercer valor {}", tuple.0,tuple.1, tuple.2);
}

fn suma(a: i32, b: i32) -> i32 {
    a + b
}

fn factorial(a: i32) -> i32 {
    if a <= 1 {
        1
    } else {
        a * factorial(a - 1)
    }
}
