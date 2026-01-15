/// Ultra-basic Rust test to isolate memory safety issue
/// If this crashes, the problem is not with universal model code

#[cfg(test)]
mod tests {
    #[test]
    fn test_basic_rust() {
        // Test 1: Basic integer operations
        let x = 42;
        let y = x + 8;
        assert_eq!(y, 50);
        println!("Basic integer math works: {} + 8 = {}", x, y);
    }

    #[test]
    fn test_basic_float() {
        // Test 2: Basic float operations
        let a = 0.5;
        let b = a * 2.0;
        assert_eq!(b, 1.0);
        println!("Basic float math works: {} * 2.0 = {}", a, b);
    }

    #[test]
    fn test_basic_struct() {
        // Test 3: Basic struct creation
        struct Simple {
            value: f64,
        }

        let s = Simple { value: 0.5 };
        assert_eq!(s.value, 0.5);
        println!("Basic struct works: value = {}", s.value);
    }

    #[test]
    fn test_basic_println() {
        // Test 4: Just println to see if basic I/O works
        println!("Basic println works - test environment is functional");
    }
}
