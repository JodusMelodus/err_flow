use std::fmt::Debug;

pub trait ResultExt<T, E> {
    /// Use this on a `Result<T, E>` type to panic when an error is present
    /// but propagate when in a build other than debug.
    fn debug_panic(self) -> Result<T, E>;
}

impl<T, E: Debug> ResultExt<T, E> for Result<T, E> {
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
}
