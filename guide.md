# NFT Staking Core: Instruction Build Guide

No code. This tells you what goes in each file, which accounts each instruction needs, how to initialise them and what each handler must do.

---

## 0. Project setup

### Dependencies
| Crate | Notes |
|---|---|
| `anchor-lang` | Enable `init-if-needed` |
| `anchor-spl` | Token and associated token interfaces. Add `anchor-spl/idl-build` to the `idl-build` feature |
| `mpl-core` | `default-features = false`. With Anchor 0.31 use feature `anchor`. With 0.32 use `anchor` and `anchor-0-32` |

- Pin Rust 1.89.0 or newer in `rust-toolchain.toml`.
- On Anchor 1.x, check the `mpl-core` feature list on docs.rs before choosing a version. The Metaplex guide used here covers 0.31 and 0.32.
- Run `anchor keys sync` before the first deploy.
- Core program ID: `CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d`. Your local test environment must load it (clone it in `Anchor.toml`, or dump it for LiteSVM).

### File roles
| File | Holds | Must not hold |
|---|---|---|
| `lib.rs` | `declare_id!`, `#[program]`, one thin function per instruction that calls its handler | Logic |
| `constants.rs` | PDA seeds, attribute keys, seconds per day, trading hours, crank window | State |
| `error.rs` | One `#[error_code]` enum | |
| `state/config.rs` | `Config` account | Logic |
| `state/oracle.rs` | `Oracle` account | |
| `instructions/mod.rs` | `pub mod` and `pub use` for each instruction | |
| `instructions/<name>.rs` | One accounts struct and its handler | Other instructions |
| `utils.rs` (recommended) | Reward maths, attribute read/write, `total_staked` change, mint rewards | Accounts structs |

### Shape of every instruction file
1. Imports.
2. `#[derive(Accounts)]` struct, with `#[instruction(...)]` only if seeds or constraints use an argument.
3. Handler, as a free function or an `impl` method. It takes the context (and `bumps`) and returns `Result<()>`.
4. Inside the handler, keep this order: **check → read → calculate → write → CPI**. A failed instruction rolls back completely.

---

## 1. State and PDAs

### `Config` (one per collection)
| Field | Purpose |
|---|---|
| `admin` | Who may run admin instructions |
| `collection` | The collection this config serves |
| `points_per_day` | Whole tokens earned per staked day |
| `freeze_period_days` | Minimum stake before unstaking |
| `burn_bonus` | One-time bonus for burning |
| `bump`, `rewards_bump`, `authority_bump` | Stored canonical bumps |

### `Oracle`
| Field | Purpose |
|---|---|
| `validation` | Core's `OracleValidation`. **Must be the first field** |
| `bump`, `vault_bump` | Stored bumps |

### PDAs
| PDA | Seeds | Role |
|---|---|---|
| `config` | `"config"`, collection | Settings and **mint authority** |
| `rewards_mint` | `"rewards"`, config | Reward token mint |
| `update_authority` | `"update_authority"`, collection | Collection update authority and freeze/burn delegate |
| `oracle` | `"oracle"`, collection | Validation results |
| `crank_vault` | `"crank_vault"`, oracle | System-owned lamport vault, no data |

### Attributes (all values are strings)
| Where | Key | Meaning |
|---|---|---|
| Asset | `staked` | `"true"` or `"false"` |
| Asset | `staked_at` | Timestamp, used for the freeze period |
| Asset | `last_claimed_at` | Timestamp, used for rewards |
| Collection | `total_staked` | Number of staked assets |

---

## 2. Rules for all accounts

- `init` needs `payer`, `space` (8 + `InitSpace`), `seeds`, `bump` and the system program.
- After creation, use `bump = stored_bump`.
- Deserialize assets as `BaseAssetV1` and collections as `BaseCollectionV1`.
- Every asset instruction must check:
  - `asset.owner` equals the signer.
  - `asset.update_authority` is `Collection(this collection)`.
  - `config` is derived from this collection.
- Pin the Core program with an `address` constraint.
- Every `UncheckedAccount` needs a `/// CHECK:` comment explaining why it is safe.
- Mark `mut` on anything that changes: payer, asset, collection (when its data changes), mint, ATA, vault.
- `Box` large accounts if you hit stack errors.
- PDA signs a CPI with `invoke_signed` and its seeds plus bump.
- Always pass the collection to Core CPIs on a collection asset.

---

## 3. Instructions

**Run order:** `create_collection` → `initialize_config` → `mint_nft` → `stake` → `claim_rewards` / `unstake` / `burn_staked_nft`.

### 3.1 `create_collection`
**File:** `instructions/create_collection.rs`
**Args:** `name`, `uri`

| Account | Type / constraint | Why |
|---|---|---|
| `admin` | Signer, mut | Pays |
| `collection` | Signer, mut | New keypair from the client |
| `update_authority` | Unchecked PDA, seeds | Becomes collection authority |
| `system_program` | Program | |
| `core_program` | Address = Core ID | |

**Handler**
1. CPI `CreateCollectionV2` with `update_authority` set to your PDA.
2. Include an `Attributes` plugin with `total_staked = "0"`.

**Test:** the collection exists, the authority is the PDA and the counter is 0.

### 3.2 `initialize_config`
**File:** `instructions/initialize_config.rs`
**Args:** `points_per_day`, `freeze_period_days`, `burn_bonus`

| Account | Type / constraint | Why |
|---|---|---|
| `admin` | Signer, mut | Pays |
| `collection` | Signer, `BaseCollectionV1` | Co-signing stops someone else claiming the config |
| `update_authority` | PDA, seeds | Check it matches the collection's authority |
| `config` | `init`, PDA | Settings |
| `rewards_mint` | `init`, PDA, `mint::authority = config`, 6 decimals | Reward token |
| `system_program`, `token_program` | Programs | |

**Handler**
1. Reject zero `points_per_day`.
2. Store every field and all three bumps.

**Client:** the collection keypair signs both this and `create_collection`, so send them in one transaction.

### 3.3 `mint_nft`
**File:** `instructions/mint_nft.rs`
**Args:** `name`, `uri`

| Account | Type / constraint | Why |
|---|---|---|
| `admin` | Signer, mut, `has_one` on config | Controls supply |
| `owner` | Unchecked | Receives the NFT |
| `asset` | Signer, mut | New keypair |
| `collection` | mut | Core updates its size |
| `config`, `update_authority` | PDAs | |
| `system_program`, `core_program` | Programs | |

**Handler:** CPI `CreateV2` with asset, collection, owner, payer. The `update_authority` PDA signs as authority.

**Keep minting admin-only.** Free public minting plus a burn bonus lets anyone farm unlimited tokens.

### 3.4 `stake`
**File:** `instructions/stake.rs`

| Account | Type / constraint |
|---|---|
| `owner` | Signer, mut |
| `asset` | mut, `BaseAssetV1`, owner and collection checks |
| `collection` | mut, `BaseCollectionV1` |
| `config`, `update_authority` | PDAs |
| `system_program`, `core_program` | Programs |

**Handler**
1. Fetch asset attributes. Fail with `AlreadyStaked` if `staked` is `"true"`.
2. Set `staked`, `staked_at = now`, `last_claimed_at = now`. Add the plugin if missing, otherwise update it. The PDA signs.
3. Add `FreezeDelegate { frozen: true }` with authority = your PDA. **The owner signs.**
4. Add `BurnDelegate` with authority = your PDA. **The owner signs.**
5. Increment `total_staked`.

**Test:** transfer and burn by the owner both fail, and the counter is 1.

### 3.5 `claim_rewards` (Task 1.1)
**File:** `instructions/claim_rewards.rs`

| Account | Type / constraint |
|---|---|
| `owner` | Signer, mut |
| `asset` | mut, owner and collection checks |
| `collection` | As above (read, passed to CPI) |
| `config`, `update_authority` | PDAs |
| `rewards_mint` | mut, seeds |
| `user_ata` | `init_if_needed`, payer = owner, mint = `rewards_mint`, authority = owner |
| `system_program`, `token_program`, `associated_token_program`, `core_program` | Programs |

**Handler**
1. Require staked.
2. `days = (now - last_claimed_at) / 86400`. Fail with `NothingToClaim` if 0.
3. `amount = days × points_per_day × 10^decimals`, all checked maths.
4. Move `last_claimed_at` forward by `days × 86400`, not to `now`, so partial days are kept.
5. CPI `mint_to`, signed by `config`.

Do not touch `staked_at`, `FreezeDelegate` or the counter.

**Test:** balance rises, the NFT stays frozen and a second claim fails.

### 3.6 `unstake`
**File:** `instructions/unstake.rs`

**Accounts:** same as `claim_rewards`, with `collection` mut.

**Handler**
1. Require staked.
2. Require `now - staked_at >= freeze_period_days × 86400`.
3. Calculate pending rewards. Zero is allowed here.
4. Set `staked = "false"` and both timestamps to `"0"`.
5. Update `FreezeDelegate` to `frozen: false`. PDA signs.
6. Remove `FreezeDelegate` and `BurnDelegate`. Owner signs.
7. Decrement `total_staked`.
8. Mint rewards if greater than 0.

**Test:** the owner can transfer again, and can stake again.

### 3.7 `burn_staked_nft` (Task 1.2)
**File:** `instructions/burn_staked_nft.rs`

**Accounts:** same as `claim_rewards`, with `asset` and `collection` both mut.

**Handler**
1. Require staked.
2. Require the freeze period to have passed (design choice, prevents instant farming).
3. `total = pending + burn_bonus`, checked.
4. Update `FreezeDelegate` to `frozen: false`. **Required**, because regular `BurnDelegate` cannot burn a frozen asset.
5. CPI `BurnV1` with the PDA as authority and the owner as payer.
6. Decrement `total_staked`.
7. Mint `total`.

Do not read the asset after the burn.

**Test:** asset is gone, balance includes the bonus and the counter drops.

### 3.8 Collection stats (Task 1.3)
No new instruction. Put one helper in `utils.rs`:
1. Take a change of +1 or -1.
2. Fetch the collection `Attributes`.
3. Parse `total_staked` and apply checked maths.
4. Write back the **whole list**, because an update replaces it.
5. CPI `UpdateCollectionPluginV1`, PDA signs. Add the plugin first if it is missing.

---

## 4. Oracle (Task 2, optional)

**Run order:** `initialize_oracle` → `fund_crank_vault` → `add_oracle_plugin` → `crank_oracle` → `transfer_nft`.

### 4.1 `initialize_oracle`
| Account | Type / constraint |
|---|---|
| `admin` | Signer, mut, `has_one` on config |
| `config`, `collection` | Existing |
| `oracle` | `init`, PDA |
| `crank_vault` | PDA, seeds (derive only) |
| `system_program` | Program |

**Handler**
1. Read `Clock`.
2. Set `transfer` to `Pass` if 09:00 ≤ time < 17:00 UTC, else `Rejected`.
3. Set `create`, `burn`, `update` to `Pass`.
4. Store bumps.

If the IDL build rejects Core's types, define mirror types with identical order:
- `OracleValidation`: `Uninitialized`, then `V1 { create, transfer, burn, update }`
- Result: `Approved`, `Rejected`, `Pass`

### 4.2 `fund_crank_vault`
**Args:** `lamports`
**Accounts:** funder (signer, mut), oracle, crank_vault (mut, seeds), system program.
**Handler:** system transfer into the vault. Fund at least the rent-exempt minimum plus several rewards.

### 4.3 `add_oracle_plugin`
**Accounts:** admin, config, collection (mut), update_authority, oracle, system program, Core program.

**Handler:** CPI `AddCollectionExternalPluginAdapterV1` with:
| Setting | Value |
|---|---|
| Adapter | Oracle |
| `base_address` | Oracle PDA |
| `base_address_config` | None (static address) |
| `results_offset` | `Anchor` |
| Lifecycle check | `Transfer` only |
| Check flags | Reject only (value 4) |

Run it once per collection.

### 4.4 `crank_oracle`
**Accounts:** cranker (signer, mut), oracle (mut, seeds), crank_vault (mut, seeds), system program. No admin check, since it is permissionless.

**Handler**
1. `seconds_today = unix_timestamp.rem_euclid(86400)`.
2. Work out the desired state.
3. Fail with `OracleAlreadyCurrent` if unchanged.
4. Write the new state.
5. Pay only if within 15 minutes after 09:00 or 17:00 **and** the vault stays rent-exempt after paying.
6. Pay by system transfer, signed by the vault seeds.

A late or unfunded crank still updates the state.

### 4.5 `transfer_nft`
**Accounts:** owner (signer, mut), new_owner (unchecked), asset (mut), collection, oracle (seeds), system program, Core program.

**Handler:** CPI `TransferV1`, with the oracle added as a **remaining account** (not signer, not writable).

Notes:
- The Core program enforces the Oracle, so do not rely on your own time check.
- Staked NFTs stay blocked by the freeze, whatever the time.
- Between a boundary and the next crank, the old state still applies.

---

## 5. Errors
`NotOwner`, `WrongCollection`, `Unauthorized`, `AlreadyStaked`, `NotStaked`, `FreezePeriodNotElapsed`, `NothingToClaim`, `InvalidConfig`, `InvalidAttribute`, `InvalidTimestamp`, `MathOverflow`, `OracleAlreadyCurrent`

---

## 6. Common mistakes
- Using `unwrap()` on attribute lookup or parsing. Return your own error.
- Using `+ - *` on amounts. Use checked maths.
- Overwriting other attributes during an update.
- Forgetting `mut` on collection (gives a privilege escalation error).
- Wrong signer: owner for adding and removing delegates, PDA for attributes, thaw and burn.
- Using the wallet as mint authority. It must be `config`.
- Putting `validation` anywhere but first in `Oracle`.

---

## 7. Tests
Use LiteSVM clock warping or Surfpool time travel.

| Test | Expected |
|---|---|
| Stake twice | Fails |
| Non-owner stakes, claims or burns | Fails |
| Asset from another collection | Fails |
| Claim before one day | Fails |
| Claim after several days | Exact amount |
| Claim then unstake | No double reward |
| Unstake early | Fails |
| Burn | Bonus paid, asset gone |
| Stake 2, unstake 1 | Counter is 1 |
| Transfer at 12:00 UTC after crank | Succeeds |
| Transfer at 20:00 UTC after crank | Fails |
| Crank twice | Second fails |
| Crank late | State changes, no reward |

---

## 8. Build order
- [ ] Setup, state, errors, constants
- [ ] `create_collection`, `initialize_config`, `mint_nft`
- [ ] `stake`, `unstake`
- [ ] `total_staked` helper
- [ ] `claim_rewards`
- [ ] `burn_staked_nft`
- [ ] Task 1 tests
- [ ] Oracle instructions and tests