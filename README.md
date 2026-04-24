# Project Title

Music Royalties – A Soroban Smart Contract for Artist Royalty Distribution on Stellar

## Project Vision

This project demonstrates how to build a royalty distribution system on Stellar using Soroban smart contracts. It provides a transparent, automated way to track music plays and distribute royalties to artists.

The goal is to showcase Soroban capabilities including persistent storage, access control, and on-chain logic execution.

---

## Description

A Soroban smart contract that enables artist royalty distribution on Stellar. Artists register tracks with a royalty rate, plays are recorded on-chain, and royalties are accumulated and distributed proportionally to play counts.

---

## Features

### 1. Track Registration
- Admin can register tracks with artist address and royalty per play
- Each track has a unique ID stored on-chain
- Artists cannot be changed once registered

### 2. Play Tracking
- Anyone can record a play for a registered track
- Play count is incremented on-chain
- Royalty amount is accumulated per play

### 3. Royalty Distribution
- Admin can trigger distribution of accumulated royalties
- Royalties are sent to the artist address
- Accumulated balance is reset after distribution

### 4. Track Information
- Anyone can query track details
- Returns artist, royalty per play, play count, and accumulated amount

### 5. On-chain Transparency
- All plays and distributions recorded permanently
- Anyone can verify play history and royalty status

---

## Contract Functions

| Function | Description | Auth Required |
|----------|-------------|---------------|
| `init` | Initialize the contract | No |
| `register_track` | Register a new track with artist and royalty | Admin |
| `record_play` | Record a play for a track | No |
| `distribute_royalties` | Send accumulated royalties to artist | Admin |
| `get_track_info` | Get track details | No |

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CCMB2WMWN2EABPTEPFKRCDFCREB6JDJGUXYKDLVZPBPPITWUTNXAEHPB](https://stellar.expert/explorer/testnet/tx/6d8d1bb5a07839a2cebf3d1c004029e1fe3a1cff7b1fc9068fd78cc7329a78c3)

![screenshot](https://i.ibb.co/vFY2bcv/image.png)

---


## Future Scopes

### 1. Integration with Stellar Token
- Integrate with Stellar classic assets or Soroban tokens for actual royalty payments

### 2. Payment Channels
- Implement payment channels for faster, lower-cost play tracking

### 3. Multi-track Albums
- Support album groupings with collective royalty pools

### 4. Time-based Royalties
- Add time-decay models for different royalty rates over time

### 5. Revenue Splitting
- Allow split payments to multiple artists (collaborations)

### 6. Frontend dApp
- Build a web interface for artists to register tracks and view earnings

### 7. Oracle Integration
- Integrate with off-chain play counting services for real-world plays

---

## Profile

- **Name:** :tam331
