use cap_8::basic_cli::{self, DB, People};

fn main() {
    exercise_3();
}

fn exercise_3() {
    let mut database = DB::new();

    loop {
        println!(
            "What do you want to do?
            Type \"help\" for a list of commands
            "
        );

        let input = basic_cli::s_input();

        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        match parts.as_slice() {
            ["help", ..] => println!(
                "
                Available commands:
                - add [employee] for [department] - Add an employee to a department
                - remove [employee] from [department] - Remove an employee from a department
                - remove department [department] - Remove an entire department
                - list - List all departments and employees
                - exit - Exit the program
                - help - Show this help message
                "
            ),
            ["add", name, _, department, ..] => database.add(People::from(department, name)),
            ["remove", name, _, department, ..] => {
                database.remove_employee(People::from(department, name))
            }
            ["remove", "department", department, ..] => database.remove_department(department),
            ["list", ..] => database.list(),
            ["add", ..] => {
                println!("Failed to recognize command, write 'add [employee] for [department]'")
            }
            ["exit", ..] => {
                println!("Exiting program...");
                break;
            }
            _ => println!("Unknown command. Type 'help' for available commands."),
        }
    }
}
