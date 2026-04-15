# 📘 Ticket Contract (Soroban)

Smart contract berbasis Soroban (Stellar) untuk mengelola CRUD tiket pertandingan sepak bola.

Contract ini memungkinkan pengguna untuk:
- Membuat tiket pertandingan
- Melihat daftar tiket
- Mengupdate informasi tiket
- Menghapus tiket

---

## 🚀 Fitur Utama

- Create Ticket (Tambah tiket)
- Read Ticket (Lihat semua tiket)
- Update Ticket (Edit data tiket)
- Delete Ticket (Hapus tiket)

---

## 🏗️ Struktur Data

```rust
pub struct Ticket {
    pub id: u64,
    pub match_name: String,
    pub stadium: String,
    pub date: String,
    pub price: u64,
    pub owner: Address,
}
```

Keterangan:
- id → ID unik tiket
- match_name → Nama pertandingan
- stadium → Lokasi stadion
- date → Tanggal pertandingan
- price → Harga tiket
- owner → Pemilik tiket (wallet address)

---

## ⚙️ Fungsi yang Tersedia

### 1. Get All Tickets
Mengambil seluruh data tiket dari storage.

```
get_tickets()
```

---

### 2. Create Ticket
Menambahkan tiket baru.

```
create_ticket(match_name, stadium, date, price, owner)
```

---

### 3. Update Ticket
Mengubah data tiket berdasarkan ID.

```
update_ticket(id, match_name, stadium, date, price)
```

---

### 4. Delete Ticket
Menghapus tiket berdasarkan ID.

```
delete_ticket(id)
```

---

## 🧪 Cara Build Contract

```
stellar contract build
```

---

## 🚀 Cara Deploy Contract

```
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_contract.wasm \
  --source-account YOUR_ACCOUNT \
  --network testnet
```

---

## ▶️ Cara Interact (Invoke)

Contoh create ticket:

```
stellar contract invoke \
  --id CONTRACT_ID \
  --source-account YOUR_ACCOUNT \
  --network testnet \
  -- create_ticket \
  --match_name "Barcelona vs Real Madrid" \
  --stadium "Camp Nou" \
  --date "2026-05-01" \
  --price 100 \
  --owner YOUR_ADDRESS
```

---

## 💡 Pengembangan Selanjutnya

- Validasi owner (hanya pemilik bisa update/delete)
- Tambah nomor kursi (seat number)
- Kategori tiket (VIP, Regular)
- Timestamp otomatis
- Integrasi pembayaran token

---

## 📌 Catatan

- Menggunakan instance storage
- ID tiket di-generate dengan:
```
env.prng().gen::<u64>()
```

---

## 👨‍💻 Author

Project pembelajaran Soroban Smart Contract