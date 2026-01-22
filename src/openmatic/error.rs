use crate::datetime::Weekday;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("PROGmatic profiles support at most 4 time intervals per weekday (found {0} on {1:?})")]
    TooManyTimeIntervals(usize, Weekday),
    #[error("PROGmatic profiles support 10 rooms at most (found {0})")]
    TooManyRooms(usize),
    #[error(transparent)]
    DateTimeIndeterminateOffset(#[from] time::error::IndeterminateOffset),
}
