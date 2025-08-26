use cap_8::basic_cli;
use cap_8::basic_cli::database;
use std::collections::HashMap;

fn main() {
    exercise_3();
}

fn exercise_3() {
    let mut banco_de_dados: HashMap<String, Vec<String>> = HashMap::new();

    loop {
        println!("O que você deseja fazer?");
        let input = basic_cli::s_input();
        let input: Vec<&str> = input.split_whitespace().collect();
        let mut department = String::new();
        let mut employee = String::new();

        if input[0].eq_ignore_ascii_case("sair") {
            return;
        } else if input[0].eq_ignore_ascii_case("Listar") {
            database::list(&banco_de_dados);
        } else if input[0].eq_ignore_ascii_case("adicionar") {
            if input.len() < 4 {
                println!("Comando incompleto. Use: adicionar <nome> para <departamento>");
                continue;
            }
            employee = input[1].to_string();
            if input[2].eq_ignore_ascii_case("para") {
                department = input[3].to_string();
            } else {
                println!("Argumento de manipulo de departamento invalido, tente novamente");
                continue;
            }
        } else {
            println!("Argumento de manipulação de úsuario invalido, tente novamente");
            continue;
        }
        database::add_to_db(employee, department, &mut banco_de_dados);
    }
}
