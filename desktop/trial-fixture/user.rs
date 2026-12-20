pub fn display_name(value: &str) -> String {
    value.to_owned()
}

#[cfg(test)]
mod tests {
    use super::display_name;

    #[test]
    fn display_name_trims_user_input() {
        assert_eq!(display_name("  Lord Draagon  "), "Lord Draagon");
    }
}
