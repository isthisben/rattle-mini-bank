#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bank {
    pub alice: u64,
    pub bob: u64,
}

pub fn transfer(bank: Bank, from_id: u64, to_id: u64, amount: u64) -> Bank {
    let from_bal = if from_id == 0 { bank.alice } else { bank.bob };
    let to_bal = if to_id == 0 { bank.alice } else { bank.bob };
    if from_bal < amount {
        return bank;
    }
    let new_from = from_bal - amount;
    let new_to = to_bal + amount;
    let mut out = bank;
    if from_id == 0 { out.alice = new_from; } else { out.bob = new_from; }
    if to_id == 0 { out.alice = new_to; } else { out.bob = new_to; }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alice_pays_bob() {
        let b = transfer(Bank { alice: 100, bob: 100 }, 0, 1, 40);
        assert_eq!(b, Bank { alice: 60, bob: 140 });
        assert_eq!(b.alice + b.bob, 200);
    }

    #[test]
    fn test_insufficient_funds() {
        let b = transfer(Bank { alice: 100, bob: 100 }, 0, 1, 500);
        assert_eq!(b, Bank { alice: 100, bob: 100 });
    }
}

fn main() {
    let start = Bank { alice: 100, bob: 100 };
    let hacked = transfer(start, 0, 0, 100);
    println!("Rust EXPLOIT (Alice transfers $100 to herself): alice=${} bob=${} total=${} (was $200!)",
        hacked.alice, hacked.bob, hacked.alice + hacked.bob);
}
