/// Extension methods for mapping values inside optional iterator items.
///
/// Unlike [`Iterator::filter_map`], these methods preserve `None` values
/// instead of removing them.
///
/// The mapping functions receive references to the contained values, allowing
/// the resulting items to borrow from the original iterator's data.
pub trait OptionIterExt<'a, T>: Iterator<Item = &'a Option<T>> + Sized + 'a
where T: 'a
{
    /// Maps the contained values of an iterator, leaving `None` values unchanged.
    ///
    /// The mapping function is called only for `Some` values. The resulting
    /// iterator has the same number of items as the original iterator.
    ///
    /// The returned values may borrow from the original contained values.
    ///
    /// # Examples
    ///
    /// ```
    /// use starflow_utils::iter::OptionIterExt;
    ///
    /// let values = [Some(1), None, Some(3)];
    ///
    /// let doubled: Vec<Option<i32>> = values
    ///     .iter()
    ///     .map_some(|value| value * 2)
    ///     .collect();
    ///
    /// assert_eq!(doubled, [Some(2), None, Some(6)]);
    /// ```
    #[inline]
    fn map_some<U, F>(self, mut f: F) -> impl Iterator<Item = Option<U>> + 'a
    where
        U: 'a,
        F: FnMut(&'a T) -> U + 'a
    {
        self.map(move |opt| opt.as_ref().map(&mut f))
    }

    /// Fallibly maps the contained values of an iterator, leaving `None` values unchanged.
    ///
    /// The mapping function is called only for `Some` values.
    ///
    /// Each item is converted into `Ok(Some(value))`, `Ok(None)`, or `Err(error)`,
    /// depending on the original option and the result of the mapping function.
    ///
    /// The returned values may borrow from the original contained values.
    ///
    /// # Examples
    ///
    /// ```
    /// use starflow_utils::iter::OptionIterExt;
    ///
    /// let values = [Some("1"), None, Some("3")];
    ///
    /// let parsed: Result<Vec<Option<u32>>, _> = values
    ///     .iter()
    ///     .try_map_some(|value| value.parse())
    ///     .collect();
    ///
    /// assert_eq!(parsed.unwrap(), [Some(1), None, Some(3)]);
    /// ```
    ///
    /// An error in any mapped value propagates when collecting into a `Result`:
    ///
    /// ```
    /// use starflow_utils::iter::OptionIterExt;
    ///
    /// let values = [Some("1"), None, Some("invalid")];
    ///
    /// let parsed: Result<Vec<Option<u32>>, _> = values
    ///     .iter()
    ///     .try_map_some(|value| value.parse())
    ///     .collect();
    ///
    /// assert!(parsed.is_err());
    /// ```
    #[inline]
    fn try_map_some<U, E, F>(
        self,
        mut f: F
    ) -> impl Iterator<Item = Result<Option<U>, E>> + 'a
    where
        U: 'a,
        E: 'a,
        F: FnMut(&'a T) -> Result<U, E> + 'a
    {
        self.map(move |opt| opt.as_ref().map(&mut f).transpose())
    }
}

impl<'a, I, T> OptionIterExt<'a, T> for I
where
    I: Iterator<Item = &'a Option<T>> + 'a,
    T: 'a
{
}
