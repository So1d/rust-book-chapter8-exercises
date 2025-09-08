pub mod basic_cli {
    use std::{collections::HashMap, io};

    pub struct DB {
        pub data: HashMap<String, Vec<String>>,
    }

    pub struct People {
        pub department: String,
        pub employee: String,
    }

    impl People {
        pub fn from(department: &str, employee: &str) -> People {
            People {
                department: department.to_string(),
                employee: employee.to_string(),
            }
        }
    }
    impl DB {
        pub fn new() -> DB {
            DB {
                data: HashMap::new(),
            }
        }

        pub fn add(&mut self, people: People) {
            println!(
                "The employee {} is added to the department {}",
                people.employee, people.department
            );

            self.data
                .entry(people.department)
                .or_insert_with(Vec::new)
                .push(people.employee);
        }

        pub fn list(&self) {
            for (department, employee) in &self.data {
                let mut sorted_employee = employee.clone(); // Clona só o vetor, não o DB todo
                sorted_employee.sort();
                println!(
                    "Department: {} \n employees: {:#?}",
                    department, sorted_employee
                );
            }
        }

        pub fn remove_department(&mut self, department: &str) {
            match self.data.remove(department) {
                Some(_) => println!("The department {} was removed", department),
                None => println!("Department does not exist, please try again"),
            }
        }

        pub fn remove_employee(&mut self, people: People) {
            let mut removed = false;

            self.data.entry(people.department.clone()).and_modify(|v| {
                let original_len = v.len();
                v.retain(|string| *string != people.employee);

                if v.len() < original_len {
                    removed = true
                };

                if removed {
                    println!(
                        "The employee {} was removed from {}",
                        people.employee, people.department
                    );
                } else {
                    println!(
                        "The employee {} not found in {}",
                        people.employee, people.department
                    );
                }
            });
        }
    }

    pub fn s_input() -> String {
        let mut input = String::new();
        loop {
            input.clear();
            match io::stdin().read_line(&mut input) {
                Ok(_) => break,
                Err(_) => println!("Failed to read input, please try again!"),
            }
        }
        input
    }
}
