// The ledger, first draft: ordinary Rust, proved safe.

struct Account {
    id: usize,
    owner: String,
    balance: u64,
}

struct Ledger {
    accounts: Vec<Account>,
}

impl Ledger {
    fn new() -> Ledger {
        Ledger { accounts: Vec::new() }
    }

    fn open(&mut self, owner: &str, balance: u64) -> usize {
        let id = self.accounts.len();
        let owner = owner.to_string();
        self.accounts.push(Account { id, owner, balance });
        id
    }

    fn total(&self) -> u64 {
        let mut sum = 0;
        for account in &self.accounts {
            sum += account.balance;
        }
        sum
    }

    fn transfer(&mut self, from: usize, to: usize, amount: u64) -> bool {
        let n = self.accounts.len();
        if from >= n || to >= n || self.accounts[from].balance < amount {
            return false;
        }
        self.accounts[from].balance -= amount;
        self.accounts[to].balance += amount;
        true
    }
}

fn main() {
    let mut ledger = Ledger::new();
    let ines = ledger.open("Ines", 9500);
    let tomas = ledger.open("Tomas", 5500);
    println!("total before: {}", ledger.total());
    let tries = [(ines, tomas, 1000), (tomas, ines, 9000), (ines, 7, 100)];
    for (from, to, amount) in tries {
        let ok = ledger.transfer(from, to, amount);
        println!("{} -> {}: {} ok={}", from, to, amount, ok);
    }
    for a in &ledger.accounts {
        println!("#{} {} {}", a.id, a.owner, a.balance);
    }
    println!("total after: {}", ledger.total());
}
