pub(crate) trait DefaultValue {
    fn is_default_value(&self) -> bool;
}

impl<Value: Default + PartialEq> DefaultValue for Value {
    fn is_default_value(&self) -> bool {
        let default_value = Self::default();
        *self == default_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_default_of_a_type_is_a_default_value() {
        let thousandth_counts = [0, 5];

        let default_values = thousandth_counts
            .map(|thousandth_count| thousandth_count.is_default_value());

        assert_eq!(default_values, [true, false]);
    }
}
