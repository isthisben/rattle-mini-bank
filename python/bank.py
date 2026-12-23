def transfer(bank, from_id, to_id, amount):
    if bank[from_id] < amount:
        return bank
    bank[from_id] -= amount
    bank[to_id] += amount
    return bank

# Normal test
bank = {"alice": 100, "bob": 100}
transfer(bank, "alice", "bob", 40)
assert bank["alice"] == 60 and bank["bob"] == 140 and sum(bank.values()) == 200
print("Python normal test PASSED:", bank, "total =", sum(bank.values()))

# Exploit: negative transfer
bank = {"alice": 100, "bob": 100}
transfer(bank, "alice", "bob", -1_000_000)
print("Python EXPLOIT (Alice sends -$1,000,000 to Bob):", bank, "Alice now has $" + f"{bank['alice']:,}")
