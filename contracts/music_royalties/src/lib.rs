#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map};

#[contract]
pub struct MusicRoyalties;

#[contractimpl]
impl MusicRoyalties {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Admin registers a new track with artist and royalty per play.
    /// Track data: (artist, royalty_per_play, play_count, accumulated)
    pub fn register_track(env: Env, admin: Address, track_id: u64, artist: Address, royalty_per_play: u64) {
        admin.require_auth();

        let mut tracks: Map<u64, (Address, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"tracks")
            .unwrap_or(Map::new(&env));

        if tracks.contains_key(track_id) {
            panic!("Track already registered");
        }

        // (artist, royalty_per_play, play_count, accumulated)
        tracks.set(track_id, (artist, royalty_per_play, 0u64, 0u64));
        env.storage().instance().set(&"tracks", &tracks);
    }

    /// Record a play for a track (simulated). Increments play count and accumulates royalties.
    pub fn record_play(env: Env, track_id: u64) {
        let mut tracks: Map<u64, (Address, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"tracks")
            .unwrap_or(Map::new(&env));

        let entry = tracks.get(track_id).unwrap_or_else(|| panic!("Track not found"));
        let (artist, royalty_per_play, play_count, accumulated) = entry;

        // (artist, royalty_per_play, play_count, accumulated)
        let updated_track = (artist, royalty_per_play, play_count + 1, accumulated + royalty_per_play);
        tracks.set(track_id, updated_track);
        env.storage().instance().set(&"tracks", &tracks);
    }

    /// Admin distributes accumulated royalties to the artist based on play count.
    pub fn distribute_royalties(env: Env, admin: Address, track_id: u64) {
        admin.require_auth();

        let mut tracks: Map<u64, (Address, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"tracks")
            .unwrap_or(Map::new(&env));

        let entry = tracks.get(track_id).unwrap_or_else(|| panic!("Track not found"));
        let (artist, royalty_per_play, play_count, accumulated) = entry;

        if accumulated == 0 {
            panic!("No royalties to distribute");
        }

        // Transfer accumulated royalties to artist
        // Note: Actual token transfer would require integration with Soroban Token interface
        // This is a simplified simulation where accumulated is reset after distribution

        // (artist, royalty_per_play, play_count, accumulated)
        let updated_track = (artist, royalty_per_play, play_count, 0u64);
        tracks.set(track_id, updated_track);
        env.storage().instance().set(&"tracks", &tracks);
    }

    /// Get track information: (artist, royalty_per_play, play_count, accumulated)
    pub fn get_track_info(env: Env, track_id: u64) -> (Address, u64, u64, u64) {
        let tracks: Map<u64, (Address, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"tracks")
            .unwrap_or(Map::new(&env));

        tracks.get(track_id).unwrap_or_else(|| panic!("Track not found"))
    }
}