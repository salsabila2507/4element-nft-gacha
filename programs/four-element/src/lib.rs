use anchor_lang::prelude::*;
use anchor_spl::{token::{Token, TokenAccount, Mint}, associated_token::AssociatedToken};

declare_id!("YOUR_PROGRAM_ID_HERE");

#[program]
pub mod four_element {
    use super::*;

    // Initialize game state
    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        nft_supply: u64,
        whitelist_price: u64,
        public_price: u64,
    ) -> Result<()> {
        let game_state = &mut ctx.accounts.game_state;
        game_state.authority = ctx.accounts.authority.key();
        game_state.nft_supply = nft_supply;
        game_state.whitelist_price = whitelist_price;
        game_state.public_price = public_price;
        game_state.minted_count = 0;
        game_state.bump = ctx.bumps.game_state;
        
        Ok(())
    }

    // Mint NFT with randomization
    pub fn mint_nft(
        ctx: Context<MintNFT>,
        is_whitelist: bool,
        metadata_uri: String,
        rarity: u8, // 0=common, 1=uncommon, 2=rare, 3=epic, 4=legendary, 5=mythic
        element: u8, // 0=fire, 1=water, 2=earth, 3=air
    ) -> Result<()> {
        let game_state = &mut ctx.accounts.game_state;

        // Check if mint limit reached
        require!(
            game_state.minted_count < game_state.nft_supply,
            GameError::MintLimitReached
        );

        // Check payment
        let required_lamports = if is_whitelist {
            game_state.whitelist_price
        } else {
            game_state.public_price
        };

        let payment = ctx.accounts.user.lamports();
        require!(payment >= required_lamports, GameError::InsufficientFunds);

        // Mint NFT (simplified - full implementation uses token standard)
        let nft_account = &mut ctx.accounts.nft_mint;
        
        // Create NFT entry
        let nft_data = &mut ctx.accounts.nft_data;
        nft_data.owner = ctx.accounts.user.key();
        nft_data.mint = nft_account.key();
        nft_data.rarity = rarity;
        nft_data.element = element;
        nft_data.metadata_uri = metadata_uri;
        nft_data.is_staked = false;
        nft_data.stake_start = 0;
        nft_data.token_id = game_state.minted_count;

        game_state.minted_count += 1;

        emit!(NFTMinted {
            owner: ctx.accounts.user.key(),
            token_id: nft_data.token_id,
            rarity,
            element,
        });

        Ok(())
    }

    // Stake NFT to earn rewards
    pub fn stake_nft(ctx: Context<StakeNFT>) -> Result<()> {
        let nft_data = &mut ctx.accounts.nft_data;
        
        require!(!nft_data.is_staked, GameError::AlreadyStaked);
        require!(nft_data.owner == ctx.accounts.user.key(), GameError::NotOwner);

        nft_data.is_staked = true;
        nft_data.stake_start = Clock::get()?.unix_timestamp;

        emit!(NFTStaked {
            owner: ctx.accounts.user.key(),
            token_id: nft_data.token_id,
            timestamp: nft_data.stake_start,
        });

        Ok(())
    }

    // Unstake NFT and claim rewards
    pub fn unstake_nft(ctx: Context<UnstakeNFT>) -> Result<()> {
        let nft_data = &mut ctx.accounts.nft_data;
        
        require!(nft_data.is_staked, GameError::NotStaked);
        require!(nft_data.owner == ctx.accounts.user.key(), GameError::NotOwner);

        let current_time = Clock::get()?.unix_timestamp;
        let staking_duration = current_time.saturating_sub(nft_data.stake_start);

        // Calculate rewards (simplified: 1% APY = ~0.003% per day)
        let apy_multiplier = match nft_data.rarity {
            0 => 1, // common: 1%
            1 => 2, // uncommon: 2%
            2 => 3, // rare: 3%
            3 => 5, // epic: 5%
            4 => 7, // legendary: 7%
            5 => 10, // mythic: 10%
            _ => 1,
        };

        let daily_rate = (apy_multiplier as u128 * 1_000_000) / 365;
        let days_staked = (staking_duration as u128) / 86400;
        let rewards = (1_000_000_000 * daily_rate * days_staked) / 1_000_000; // in lamports

        // Transfer rewards to user (simplified)
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.program_token_vault.key(),
            &ctx.accounts.user.key(),
            rewards as u64,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.program_token_vault.to_account_info(),
                ctx.accounts.user.to_account_info(),
            ],
        )?;

        nft_data.is_staked = false;
        nft_data.stake_start = 0;

        emit!(NFTUnstaked {
            owner: ctx.accounts.user.key(),
            token_id: nft_data.token_id,
            rewards: rewards as u64,
        });

        Ok(())
    }

    // Fuse 2 NFTs into 1 higher rarity
    pub fn fuse_nft(
        ctx: Context<FuseNFT>,
        nft1_id: u64,
        nft2_id: u64,
    ) -> Result<()> {
        let nft1 = &ctx.accounts.nft1_data;
        let nft2 = &ctx.accounts.nft2_data;

        // Validate ownership
        require!(nft1.owner == ctx.accounts.user.key(), GameError::NotOwner);
        require!(nft2.owner == ctx.accounts.user.key(), GameError::NotOwner);

        // Validate both have same rarity and element (can fuse to next tier)
        require!(nft1.rarity == nft2.rarity, GameError::RarityMismatch);
        require!(nft1.element == nft2.element, GameError::ElementMismatch);
        require!(nft1.rarity < 5, GameError::MaxRarityReached); // Can't fuse mythic

        // Burn NFT1 and NFT2 (simplified)
        // In real implementation: transfer to burn address or delete accounts

        emit!(NFTFused {
            owner: ctx.accounts.user.key(),
            nft1_id,
            nft2_id,
            new_rarity: nft1.rarity + 1,
        });

        Ok(())
    }
}

// ============ ACCOUNTS ============

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(init, payer = authority, space = 8 + GameState::LEN)]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintNFT<'info> {
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(init, payer = user, space = 8 + NFTData::LEN)]
    pub nft_data: Account<'info, NFTData>,
    pub nft_mint: Signer<'info>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct StakeNFT<'info> {
    #[account(mut)]
    pub nft_data: Account<'info, NFTData>,
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct UnstakeNFT<'info> {
    #[account(mut)]
    pub nft_data: Account<'info, NFTData>,
    #[account(mut)]
    pub program_token_vault: AccountInfo<'info>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FuseNFT<'info> {
    #[account(mut)]
    pub nft1_data: Account<'info, NFTData>,
    #[account(mut)]
    pub nft2_data: Account<'info, NFTData>,
    pub user: Signer<'info>,
}

// ============ STATE ============

#[account]
pub struct GameState {
    pub authority: Pubkey,
    pub nft_supply: u64,
    pub whitelist_price: u64,
    pub public_price: u64,
    pub minted_count: u64,
    pub bump: u8,
}

impl GameState {
    const LEN: usize = 32 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct NFTData {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub token_id: u64,
    pub rarity: u8, // 0-5
    pub element: u8, // 0-3
    pub metadata_uri: String,
    pub is_staked: bool,
    pub stake_start: i64,
}

impl NFTData {
    const LEN: usize = 32 + 32 + 8 + 1 + 1 + 200 + 1 + 8;
}

// ============ EVENTS ============

#[event]
pub struct NFTMinted {
    pub owner: Pubkey,
    pub token_id: u64,
    pub rarity: u8,
    pub element: u8,
}

#[event]
pub struct NFTStaked {
    pub owner: Pubkey,
    pub token_id: u64,
    pub timestamp: i64,
}

#[event]
pub struct NFTUnstaked {
    pub owner: Pubkey,
    pub token_id: u64,
    pub rewards: u64,
}

#[event]
pub struct NFTFused {
    pub owner: Pubkey,
    pub nft1_id: u64,
    pub nft2_id: u64,
    pub new_rarity: u8,
}

// ============ ERRORS ============

#[error_code]
pub enum GameError {
    #[msg("Mint limit reached")]
    MintLimitReached,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("NFT already staked")]
    AlreadyStaked,
    #[msg("NFT not staked")]
    NotStaked,
    #[msg("Not owner")]
    NotOwner,
    #[msg("Rarity mismatch")]
    RarityMismatch,
    #[msg("Element mismatch")]
    ElementMismatch,
    #[msg("Max rarity reached")]
    MaxRarityReached,
}
