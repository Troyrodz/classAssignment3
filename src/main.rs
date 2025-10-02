struct Student {
    name: String,
    major: String,
}

impl Student {
    // Constructor
    fn new(name: &str, major: &str) -> Self {
        Student {
            name: name.to_string(),
            major: major.to_string(),
        }
    }

    // Setter for major
    fn set_major(&mut self, new_major: &str) {
        self.major = new_major.to_string();
    }

    // Getter for major
    fn get_major(&self) -> &str {
        &self.major
    }
}

fn main() {
    // Create a new Student using constructor
    let mut student = Student::new("Troy", "Computer Science");

    // Print current major
    println!("Student: {}, Major: {}", student.name, student.get_major());

    // Change major
    student.set_major("Economics");

    // Print updated major
    println!("Updated Major: {}", student.get_major());
}
