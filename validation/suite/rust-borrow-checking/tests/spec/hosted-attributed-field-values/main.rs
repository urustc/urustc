// A field of a struct expression may have attributes, such as `cfg`. The
// value of such a field is evaluated, borrowed and dropped like any other.

struct Client {
    name: String,
}

struct Server {
    client: Client,
    #[cfg(unix)]
    length: usize,
    #[cfg(not(unix))]
    handle: usize,
}

fn length(client: &Client) -> usize {
    client.name.len()
}

// The borrow for `length` ends before `client` is moved.
fn server(client: Client) -> Server {
    Server {
        #[cfg(unix)]
        length: length(&client),
        #[cfg(not(unix))]
        handle: missing(&client),
        client,
    }
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holder<'a> {
    noisy: &'a Noisy,
    values: &'a [i32],
}

struct Counts {
    first: usize,
    second: usize,
}

fn count(noisy: &Noisy) -> usize {
    println!("count {}", noisy.0);
    noisy.0.len()
}

fn main() {
    let made = server(Client { name: "local".to_string() });
    println!("{} {}", made.client.name, made.length);

    // The temporaries of a statement live until its end.
    let counts = Counts {
        #[allow(unused_parens)]
        first: count(&Noisy("one")),
        #[allow(unused_parens)]
        second: (count(&Noisy("three"))),
    };
    println!("{} {}", counts.first, counts.second);

    // A temporary that a field borrows directly lives as long as `holder`.
    let holder = Holder {
        #[allow(unused_parens)]
        noisy: &Noisy("held"),
        #[allow(unused_parens)]
        values: (&[1, 2, 3]),
    };
    println!("{} {}", holder.noisy.0, holder.values.len());
}
