pub mod basic_cli {
    use std::io;

    pub mod database {
        use std::collections::HashMap;

        pub fn add_to_db(
            user: String,
            department: String,
            database: &mut HashMap<String, Vec<String>>,
        ) {
            database
                .entry(department)
                .or_insert_with(Vec::new)
                .push(user);
        }

        pub fn list(base: &HashMap<String, Vec<String>>) {
            for (department, employee) in base {
                let mut sorted_employee = employee.clone(); // Clona só o vetor, não o DB todo
                sorted_employee.sort();
                println!(
                    "Departamento: {} \n Funcionários: {:#?}",
                    department, sorted_employee
                );
            }
        }
    }

    pub fn s_input() -> String {
        let mut input = String::new();
        loop {
            input.clear();
            match io::stdin().read_line(&mut input) {
                Ok(_) => break,
                Err(_) => println!("Falha ao ler entrada, tente novamente!"),
            }
        }
        input
    }
}
