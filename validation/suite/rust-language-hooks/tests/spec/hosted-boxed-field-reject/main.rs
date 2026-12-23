// A destructor needs all fields of its value, also of one in a box.

struct Log(String);

impl Drop for Log {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let log = Box::new(Log("a".to_string()));
    let text: String = log.0;
    println!("{text}");
}
