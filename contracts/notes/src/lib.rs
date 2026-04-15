// #![no_std]
// use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// // Struktur data yang akan menyimpan notes
// #[contracttype]
// #[derive(Clone, Debug)]
// pub struct Note {
//     pub id: u64,
//     pub title: String,
//     pub content: String,
// }

// // Storage key untuk data notes
// // const NOTE_DATA: Symbol = symbol_short!("NOTE_DATA");

// #[contract]
// pub struct NotesContract;

// #[contractimpl]
// impl NotesContract {
//     // Fungsi untuk mendapatkan semua notes
//     pub fn get_notes(env: Env) -> Vec<Note> {
//         // 1. ambil data notes dari storage
//         return env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
//         return [];
//     }

//     // Fungsi untuk membuat note baru
//     pub fn create_note(env: Env, title: String, content: String) -> String {
//         // 1. ambil data notes dari storage
//         let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
        
//         // 2. Buat object note baru
//         let note = Note {
//             id: env.prng().gen::<u64>(),
//             title: title,
//             content: content,
//         };
        
//         // 3. tambahkan note baru ke notes lama
//         notes.push_back(note);
        
//         // 4. simpan notes ke storage
//         env.storage().instance().set(&NOTE_DATA, &notes);
        
//         return String::from_str(&env, "Notes berhasil ditambahkan");
//     }

//     // Fungsi untuk menghapus notes berdasarkan id
//     pub fn delete_note(env: Env, id: u64) -> String {
//         // 1. ambil data notes dari storage 
//         let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));

//         // 2. cari index note yang akan dihapus menggunakan perulangan
//         for i in 0..notes.len() {
//             if notes.get(i).unwrap().id == id {
//                 notes.remove(i);

//                 env.storage().instance().set(&NOTE_DATA, &notes);
//                 return String::from_str(&env, "Berhasil hapus notes");
//             }
//         }

//         return String::from_str(&env, "Notes tidak ditemukan")
//     }
// }

// mod test;











#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Symbol, Vec, Address
};

// Storage key
const TICKET_DATA: Symbol = symbol_short!("TICKET");

// Struktur data Ticket
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub id: u64,
    pub match_name: String,
    pub stadium: String,
    pub date: String,
    pub price: u64,
    pub owner: Address,
}

#[contract]
pub struct TicketContract;

#[contractimpl]
impl TicketContract {

    // ✅ Ambil semua tiket
    pub fn get_tickets(env: Env) -> Vec<Ticket> {
        env.storage()
            .instance()
            .get(&TICKET_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // ✅ Create tiket
    pub fn create_ticket(
        env: Env,
        match_name: String,
        stadium: String,
        date: String,
        price: u64,
        owner: Address,
    ) -> String {

        let mut tickets: Vec<Ticket> = env.storage()
            .instance()
            .get(&TICKET_DATA)
            .unwrap_or(Vec::new(&env));

        let ticket = Ticket {
            id: env.prng().gen::<u64>(),
            match_name,
            stadium,
            date,
            price,
            owner,
        };

        tickets.push_back(ticket);

        env.storage().instance().set(&TICKET_DATA, &tickets);

        String::from_str(&env, "Tiket berhasil dibuat")
    }

    // ✅ Update tiket
    pub fn update_ticket(
        env: Env,
        id: u64,
        match_name: String,
        stadium: String,
        date: String,
        price: u64,
    ) -> String {

        let tickets: Vec<Ticket> = env.storage()
            .instance()
            .get(&TICKET_DATA)
            .unwrap_or(Vec::new(&env));

        let mut new_tickets = Vec::new(&env);
        let mut found = false;

        for ticket in tickets.iter() {
            if ticket.id == id {
                let updated_ticket = Ticket {
                    id,
                    match_name: match_name.clone(),
                    stadium: stadium.clone(),
                    date: date.clone(),
                    price,
                    owner: ticket.owner.clone(),
                };

                new_tickets.push_back(updated_ticket);
                found = true;
            } else {
                new_tickets.push_back(ticket);
            }
        }

        if found {
            env.storage().instance().set(&TICKET_DATA, &new_tickets);
            String::from_str(&env, "Tiket berhasil diupdate")
        } else {
            String::from_str(&env, "Tiket tidak ditemukan")
        }
    }

    // ✅ Delete tiket
    pub fn delete_ticket(env: Env, id: u64) -> String {
        let tickets: Vec<Ticket> = env.storage()
            .instance()
            .get(&TICKET_DATA)
            .unwrap_or(Vec::new(&env));

        let mut new_tickets = Vec::new(&env);
        let mut found = false;

        for ticket in tickets.iter() {
            if ticket.id != id {
                new_tickets.push_back(ticket);
            } else {
                found = true;
            }
        }

        if found {
            env.storage().instance().set(&TICKET_DATA, &new_tickets);
            String::from_str(&env, "Tiket berhasil dihapus")
        } else {
            String::from_str(&env, "Tiket tidak ditemukan")
        }
    }
}

mod test;













/* --- CONTOH SCRIPT ---

pub fn get_notes(env: Env) -> Vec<Note> {
    // 1. ambil data notes dari storage
    return env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
}

// Fungsi untuk membuat note baru
pub fn create_note(env: Env, title: String, content: String) -> String {
    // 1. ambil data notes dari storage
    let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
    
    // 2. Buat object note baru
    let note = Note {
        id: env.prng().gen::<u64>(),
        title: title,
        content: content,
    };
    
    // 3. tambahkan note baru ke notes lama
    notes.push_back(note);
    
    // 4. simpan notes ke storage
    env.storage().instance().set(&NOTE_DATA, &notes);
    
    return String::from_str(&env, "Notes berhasil ditambahkan");
}

// Fungsi untuk menghapus notes berdasarkan id
pub fn delete_note(env: Env, id: u64) -> String {
    // 1. ambil data notes dari storage 
    let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));

    // 2. cari index note yang akan dihapus menggunakan perulangan
    for i in 0..notes.len() {
        if notes.get(i).unwrap().id == id {
            notes.remove(i);

            env.storage().instance().set(&NOTE_DATA, &notes);
            return String::from_str(&env, "Berhasil hapus notes");
        }
    }

    return String::from_str(&env, "Notes tidak ditemukan")
}


*/