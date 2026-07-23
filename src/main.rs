// ========== Funções Duplicadas ==========
// fn contar_posicoes_inteiros(array: &[i32]) -> usize {
//     array.len()
// }
//
// fn contar_posicoes_float(array: &[f32]) -> usize {
//     array.len()
// }
//
// fn contar_posicoes_strings(array: &[&str]) -> usize {
//     array.len()
// }
//
// fn main() {
//     let array_inteiros = [1, 2, 3, 4, 5];
//     let array_float = [1.1, 2.2, 3.3, 4.4];
//     let array_strings = ["Hello", "World", "Rust"];
//
//     println!("Total int: {}", contar_posicoes_inteiros(&array_inteiros));
//     println!("Total float: {}", contar_posicoes_float(&array_float));
//     println!("Total str: {}", contar_posicoes_strings(&array_strings));
// }

// ========== Resolução do Generics ==========

// fn contar_posicoes<T>(array: &[T]) -> usize {
//     array.len()
// }
//
// fn main() {
//     let array_inteiros = [1, 2, 3, 4, 5];
//     let array_float = [1.1, 2.2, 3.3, 4.4];
//     let array_strings = ["Hello", "World", "Rust"];
//
//     println!("Total int: {}", contar_posicoes(&array_inteiros));
//     println!("Total float: {}", contar_posicoes(&array_float));
//     println!("Total str: {}", contar_posicoes(&array_strings));
// }

// ========== Função duplicada por objetivo ==========

// fn quantidade_digitos_inteiro(i: i32) -> usize {
//     i.to_string().chars().count()
// }
//
// fn quantidade_digitos_float(f: f32) -> usize {
//     f.to_string().chars().count()
// }
//
// fn quantidade_caracteres_string(s: &str) -> usize {
//     s.chars().count()
// }
//
// fn main() {
//     let int_val = 12345;
//     let float_val = 123.45;
//     let string_val = "Hello, world";
//
//     println!("Total int: {}", quantidade_digitos_inteiro(int_val));
//     println!("Total float: {}", quantidade_digitos_float(float_val));
//     println!("Total str: {}", quantidade_caracteres_string(string_val));
// }

// ========== Função duplicada por objetivo [Erro] ==========

// fn quantidade_digitos<T>(i: T) -> usize {
//     i.to_string().chars().count()
// }
//
//
// fn main() {
//     let int_val = 12345;
//     let float_val = 123.45;
//     let string_val = "Hello, world";
//
//     println!("Total int: {}", quantidade_digitos(int_val));
//     println!("Total float: {}", quantidade_digitos(float_val));
//     println!("Total str: {}", quantidade_digitos(string_val));
// }

// ========== Resolução do Generics ==========

// trait ContaCaracteres {
//     fn conta_caracteres(&self) -> usize;
// }
//
// impl ContaCaracteres for i32 {
//     fn conta_caracteres(&self) -> usize {
//         self.to_string().chars().count()
//     }
// }
//
// impl ContaCaracteres for f64 {
//     fn conta_caracteres(&self) -> usize {
//         self.to_string().chars().count()
//     }
// }
//
// impl<'a> ContaCaracteres for &'a str {
//     fn conta_caracteres(&self) -> usize {
//         self.chars().count()
//     }
// }
//
// trait Animal {
//     fn existir(&self) {
//         println!("Animal existe")
//     }
// }
//
// struct Cachorro {
//     nome: String,
// }
// impl Animal for Cachorro {
//     fn existir(&self) {
//         println!("{} existe", self.nome);
//     }
// }
//
// struct Gato {
//     nome: String,
// }
// impl Animal for Gato {
//     fn existir(&self) {
//         println!("{} existe", self.nome);
//     }
// }
//
// fn pega_Animal<A>(a: A)
// where
//     A: Animal
// {
//     a.existir();
// }
//
// fn quantidade_digitos<T>(i: T) -> usize
// where
//     T: ContaCaracteres
// {
//     i.conta_caracteres()
// }
//
//
// fn main() {
//     let int_val = 12345;
//     let float_val = 123.45;
//     let string_val = "Hello, world";
//
//     println!("Total int: {}", quantidade_digitos(int_val));
//     println!("Total float: {}", quantidade_digitos(float_val));
//     println!("Total str: {}", quantidade_digitos(string_val));
//
//     let gato = Gato { nome: String::from("Whiskers") };
//     let cachorro = Cachorro { nome: String::from("Buddy") };
//
//     pega_Animal(gato);
//     pega_Animal(cachorro);
// }

// use std::fmt::Display;
//
// fn quantidade_digitos<T: Display>(valor: T) -> usize {
//     valor.to_string().chars().count()
// }
//
//
// fn main() {
//     let int_val = 12345;
//     let float_val = 123.45;
//     let string_val = "Hello, world";
//
//
//     println!("Total int: {}", quantidade_digitos(int_val));
//     println!("Total float: {}", quantidade_digitos(float_val));
//     println!("Total str: {}", quantidade_digitos(&string_val));
//
//     let plank_segundo = 1f64 * 10f64.powi(-43);
//
//     println!("Um plank segundo é: {} seg", plank_segundo);
// }

// use std::fmt::Debug;
//
// fn compare_and_display<T, U>(a: T, b: U)
// where
//     T: PartialOrd + Debug,
//     U: Into<T>,
// {
//     let b: T = b.into();
//     if a > b {
//         println!("{:?} is greater than {:?}", a, b);
//     } else {
//         println!("{:?} is less than or equal to {:?}", a, b);
//     }
// }
//
//  fn main() {
//     compare_and_display(10, 5);
// }

// trait DatabaseService {
//     fn save_message(&self, message: &str);
//     fn show_message(&self) -> String;
// }
//
// struct MySQLServer;
//
// impl DatabaseService for MySQLServer {
//     fn save_message(&self, message: &str) {
//         println!("Saving '{}' to MySQL", message);
//     }
//
//     fn show_message(&self) -> String {
//         let message = "Message from MySQL";
//         println!("Fetching message from MySQL: {}", message);
//         message.to_string()
//     }
// }
//
// struct PostgresSQLService;
//
// impl DatabaseService for PostgresSQLService {
//     fn save_message(&self, message: &str) {
//         println!("Saving '{}' to PostgresSQL", message);
//     }
//
//     fn show_message(&self) -> String {
//         let message = "Message from PostgresSQL";
//         println!("Fetching message from PostgresSQL: {}", message);
//         message.to_string()
//     }
// }
//
// struct GenericService<T: DatabaseService> {
//     database_service: T,
// }
//
// impl<T: DatabaseService> GenericService<T> {
//     fn new(database_service: T) -> Self {
//         Self { database_service }
//     }
//
//     fn save_message(&self, message: &str) {
//         self.database_service.save_message(message);
//     }
//
//     fn show_message(&self) -> String {
//         self.database_service.show_message()
//     }
// }
//
// fn main() {
//     let mysql_service = MySQLServer;
//     let postgresql_service = PostgresSQLService;
//
//     let mysql_generic_service = GenericService::new(mysql_service);
//     let postgresql_generic_service = GenericService::new(postgresql_service);
//
//     mysql_generic_service.save_message("Hello from MySQL");
//     let message_from_mysql = mysql_generic_service.show_message();
//     println!("{}", message_from_mysql);
//
//     postgresql_generic_service.save_message("Hello, from PostgresSQL");
//     let message_from_postgres = postgresql_generic_service.show_message();
//     println!("{}", message_from_postgres);
// }

// use serde::Serialize;
// use serde_json::to_string_pretty;
//
// #[derive(Serialize)]
// struct Produto {
//     id: u32,
//     name: String,
//     price: f64
// }
//
// #[derive(Serialize)]
// struct Cliente {
//     id: u32,
//     name: String,
//     email: String
// }
//
// fn imprimir_propriedades<T: Serialize>(item: &T) {
//     let json = to_string_pretty(item).unwrap_or_else(|_| "Falha na serealização".parse().unwrap());
//     println!("{}", json);
// }
//
// fn main() {
//     let produto = Produto {
//         id: 1,
//         name: "Produto 1".to_string(),
//         price: 10.0
//     };
//
//     let cliente = Cliente {
//         id: 1,
//         name: "Samuel".to_string(),
//         email: "samuel@email.com".to_string()
//     };
//
//     imprimir_propriedades(&produto);
//     imprimir_propriedades(&cliente);
// }

use std::fmt::Debug;
use serde::Serialize;
use serde_json::to_string_pretty;

#[derive(Serialize)]
struct Produto {
    id: u32,
    name: String,
    price: f64
}

#[derive(Serialize)]
struct Cliente {
    id: u32,
    name: String,
    email: String
}

fn imprimir_propriedades(item: &impl Serialize) {
    let json = to_string_pretty(item)
        .unwrap_or_else(|_| "Falha na serealização".parse().unwrap());
    println!("{}", json);
}

fn main() {
    let produto = Produto {
        id: 1,
        name: "Produto 1".to_string(),
        price: 10.0
    };

    let cliente = Cliente {
        id: 1,
        name: "Samuel".to_string(),
        email: "samuel@email.com".to_string()
    };

    imprimir_propriedades(&produto);
    imprimir_propriedades(&cliente);
}

/*
===== Conclusão =====
código 1 usa generics com trait bounds explicitamente, o que é útil quando você quer clareza
total sobre a genericidade e está preparado para lidar com a verbosidade.

Codigo 2 simplifica a assinatura da função usando impl Trait, tornando o código mais limpo,
fácil de ler, mantendo a eficiência da monomorfização. Se fosse usado &dyn Serialize,
introduziria polimorfismo dinâmico com uma ligeira penalidade de desempenho, mas com benefícios
de flexibilidade.
*/