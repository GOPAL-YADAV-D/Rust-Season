#[derive(Debug)]
enum Cereal {
    Barley, Millet, Oats, Rice, Rye, Wheat, Spelt,
}

fn main() {
    let mut grains: Vec<Cereal> = vec![];
    grains.push(Cereal::Oats);
    drop(grains);
    println!("{:?}", grains);
}