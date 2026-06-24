use crate::contracts::extractor::Contract;

pub fn signatures_compatible(existing: &Contract, observed: &Contract) -> bool {
    existing.symbol_type == observed.symbol_type
        && existing.params == observed.params
        && existing.returns_type == observed.returns_type
}
