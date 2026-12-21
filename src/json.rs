//! Reading a JSON object the way an item is written: only the keys it
//! defines, and each of them once.

/// Checks that `value` is an object whose keys are all in `defined`, and that
/// no key is written twice.
///
/// Each key is looked up in `defined`; the first key either not listed or met
/// a second time is reported as an error. Reading the members themselves is
/// left to the caller: this only compares keys, it never interprets them.
pub fn check_members(
    value: nojson::RawJsonValue<'_, '_>,
    defined: &[&str],
) -> Result<(), nojson::JsonParseError> {
    let mut seen = Vec::<String>::with_capacity(defined.len());
    for (member, _) in value.to_object()? {
        let key = member.to_unquoted_string_str()?;
        if !defined.contains(&key.as_ref()) {
            return Err(member.invalid(format!("`{key}` is not defined here")));
        }
        if seen.iter().any(|seen| seen == key.as_ref()) {
            return Err(member.invalid(format!("`{key}` is written twice")));
        }
        seen.push(key.into_owned());
    }
    Ok(())
}

/// Writes `value` on one line, whatever the indent the formatter around it
/// was given.
///
/// The members whose value is an array of words or of rows of cells are
/// written with this: the array and its elements take no indent of their
/// own, so the whole member is one line.
pub(crate) fn one_line<T: ?Sized + nojson::DisplayJson>(value: &T) -> impl nojson::DisplayJson {
    nojson::json(move |f| {
        f.set_indent_size(0);
        f.value(value)
    })
}
