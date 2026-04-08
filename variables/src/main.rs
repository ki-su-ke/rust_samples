fn main() {
    //
    //mutable or immutable
    // let x = 5;
    let mut x = 5;
    println!("The value of x is: {}", x);
    x = 6;
    println!("The value of x is: {}", x);
    //
    //---------------------
    // shadowing
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of x in the innner scope is: {}", x);
    }
    println!("The value of x in the outer scope is: {}", x);
    /*
    
    */
}
