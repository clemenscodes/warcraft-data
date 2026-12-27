pub trait Entry {
    fn merge_entry(self, supplement: Self) -> Self;
}
