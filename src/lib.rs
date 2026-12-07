pub trait ResultExt<T, E> {
    /// Use this on a `Result<T, E>` type to panic when an error is present
    /// but propagate when in a build other than debug.
    fn debug_panic(self) -> Result<T, E>;
    /// Same as `debug_panic` but with extra predicate.
    fn debug_panic_if(self, predicate: bool) -> Result<T, E>;
}

impl<T, E: std::fmt::Debug> ResultExt<T, E> for Result<T, E> {
    #[track_caller]
    fn debug_panic(self) -> Result<T, E> {
        match self {
            Ok(v) => Ok(v),
            Err(e) => {
                if cfg!(debug_assertions) {
                    panic!("Unhandled error: {e:?}");
                }
                Err(e)
            }
        }
    }

    #[track_caller]
    fn debug_panic_if(self, predicate: bool) -> Result<T, E> {
        match self {
            Ok(v) => Ok(v),
            Err(e) => {
                if cfg!(debug_assertions) && predicate {
                    panic!("Unhandled error: {e:?}");
                }
                Err(e)
            }
        }
    }
}
