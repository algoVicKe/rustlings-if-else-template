fn bigger(a: i32, b: i32) -> i32 {
    // TODO: Complete this function to return the bigger number!
    // If both numbers are equal, any of them can be returned.
    // Do not use:
    // - another function call
    // - additional variables
    if a > b {
        return a;
    }

    b

}

fn main() {
    // You can optionally experiment here.
    println!("In this fuction,I used an if-else construct to return the bigger number from the two arguments passed in the bigger() function.I learnt that the parameters in the if statement don't need to be enclosed in parenthesis '()' and that the else statement can be implicitly returned(No need to use an actual 'return' keyword)");

    println!("\nThe bigger number is {}",bigger(4,10));
}

// Don't mind this for now :)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_is_bigger_than_eight() {
        assert_eq!(10, bigger(10, 8));
    }

    #[test]
    fn fortytwo_is_bigger_than_thirtytwo() {
        assert_eq!(42, bigger(32, 42));
    }

    #[test]
    fn equal_numbers() {
        assert_eq!(42, bigger(42, 42));
    }
}
