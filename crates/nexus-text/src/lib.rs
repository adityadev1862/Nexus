pub fn name() -> &'static str {
    "nexus"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_returns_nexus() {
        assert_eq!(name(), "nexus-broken");
    }
}
