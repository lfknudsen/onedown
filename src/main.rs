extern crate html2md;

fn main() {
    println!("Hello, world!");
    let md = html2md::rewrite_html("<h1>Header!!</h1>\n<p>Body text...!</p>", false);
    println!("{md}");
}
