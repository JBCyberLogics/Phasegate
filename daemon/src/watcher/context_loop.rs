pub fn should_inject_context(turn_number: u64) -> bool {
    turn_number > 0 && turn_number % 10 == 0
}
