//! A bound may fix the associated type of one application and leave the
//! same associated type of another open. `P::Next` stays a type of its
//! own below, so a premise about it says nothing of `Frame<_>`.

trait Page: Sized {
    type Next: IntoPage;
    type Last: IntoPage<Page = End>;
    fn next(&self) -> Self::Next;
    fn last(&self) -> Self::Last;
    fn title(&self) -> String;
}

trait IntoPage {
    type Page: Page;
    fn into_page(self) -> Self::Page;
}

impl<P: Page> IntoPage for P {
    type Page = P;
    fn into_page(self) -> P {
        self
    }
}

struct End;

impl Page for End {
    type Next = End;
    type Last = End;
    fn next(&self) -> End {
        End
    }
    fn last(&self) -> End {
        End
    }
    fn title(&self) -> String {
        "end".to_string()
    }
}

struct Chapter(u32);

impl Page for Chapter {
    type Next = u32;
    type Last = End;
    fn next(&self) -> u32 {
        self.0 + 1
    }
    fn last(&self) -> End {
        End
    }
    fn title(&self) -> String {
        format!("chapter {}", self.0)
    }
}

impl IntoPage for u32 {
    type Page = Chapter;
    fn into_page(self) -> Chapter {
        Chapter(self)
    }
}

struct Frame<P>(P, char);

trait Show {
    type Inner;
    fn framed(self) -> Frame<Self::Inner>;
    fn show(self, border: char) -> String;
}

impl<T: IntoPage> Show for T {
    type Inner = T::Page;
    fn framed(self) -> Frame<T::Page> {
        Frame(self.into_page(), '|')
    }
    fn show(self, border: char) -> String {
        // The receiver is a `Frame<T::Page>`, which is no page.
        self.framed().show(border)
    }
}

impl<P: Page> Show for Frame<P> {
    type Inner = P;
    fn framed(self) -> Frame<P> {
        self
    }
    fn show(self, border: char) -> String {
        let Frame(page, side) = self.framed();
        let next = page.next().into_page().title();
        let last = page.last().into_page().title();
        format!("{border}{side} {}, {next} .. {last} {side}{border}", page.title())
    }
}

fn main() {
    println!("{}", 4u32.show('#'));
    println!("{}", End.show('='));
    println!("{}", Frame(Chapter(9), '!').show('*'));
}
