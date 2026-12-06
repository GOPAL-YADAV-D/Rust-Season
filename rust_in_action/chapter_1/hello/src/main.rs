fn main() {
    greet_world();
}

fn greet_world(){
    println!("Hello, world!");
    let southern_germany = "Grüß Gott!";
    let japan = "こんにちは";
    let regions = [southern_germany, japan];
    for region in regions.iter() {
        println!("{}", &region);
    }
}

// I have questions : What happens if i don't use !?, What happens if i don't use &?, What happens with the compiler in terms of errors ?
// And How can i replicated the memory errors that rust is said to be good at preventing?