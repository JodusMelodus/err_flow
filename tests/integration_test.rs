mod debug_panic {
    use err_flow::ResultExt;

    #[test]
    fn test_success() {
        let contents = std::fs::read_to_string("README.md").debug_panic().unwrap();
        assert!(!contents.is_empty());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn test_failure_panics_in_debug() {
        let _ = std::fs::read_to_string("does not exists.txt").debug_panic();
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn test_failure_propagates_in_release() {
        let result = std::fs::read_to_string("does not exists.txt").debug_panic();
        assert!(result.is_err());
    }
}

mod debug_panic_if {
    use err_flow::ResultExt;

    #[test]
    fn test_success() {
        let contents = std::fs::read_to_string("README.md")
            .debug_panic_if(true)
            .unwrap();
        assert!(!contents.is_empty());
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic]
    fn test_failure_panics_in_debug() {
        let _ = std::fs::read_to_string("does not exists.txt").debug_panic_if(true);
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn test_failure_propagates_in_release() {
        let result = std::fs::read_to_string("does not exists.txt").debug_panic_if(true);
        assert!(result.is_err());
    }
}
