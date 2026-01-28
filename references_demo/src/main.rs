fn main() {
    let mut x = Vec::new();
    for i in 1..=10 {
        x.push(i);
    }
    passed_immutable_vec(&x);
    passed_mutable_vec(&mut x);
    println!("Verify that original vec is now reversed.");
    println!("Original vec: {:?}", x);
}

fn passed_immutable_vec(x: &Vec<u64>) {
    println!("Immutable unmodified reference of 1 to 10 vector: {:?}", &x)
}

fn passed_mutable_vec(x: &mut Vec<u64>) {
    x.reverse();
    println!("Mutable reference to the same vector that was reversed in this function: {:?}", x);
}
