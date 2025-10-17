use anchor_lang::prelude::*;

declare_id!("GhtbscC2ZX5HicHkArs96qvhBMxeCETkxmJHNwnWSgc");

#[program]
pub mod crowdfunding {
    use super::*;

    pub fn create(ctx: Context<Create>, name: String, description: String) -> Result<()> {
        let campaign = &mut ctx.accounts.campaign; // get the fundraiser folder
        campaign.name = name;                      //write the title 
        campaign.description = description;        // write what it's for
        campaign.amount_donated = 0;               // start counter at 0
        campaign.admin = *ctx.accounts.user.key;   // tranfer ownership to campaign account
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let campaign = &mut ctx.accounts.campaign;
        let user = &mut ctx.accounts.user;

        // this check if campaign account is the owner of this account
        if campaign.admin != *user.key {
            return Err(ProgramError::IncorrectProgramId.into());
        }

        // check how much money must stay in the account to keep it open
        let rent_balance = Rent::get()?.minimum_balance(campaign.to_account_info().data_len());

        // check if i have enuogh money and if it is available for withdrawal
        if **campaign.to_account_info().lamports.borrow() - rent_balance < amount {
            return Err(ProgramError::InsufficientFunds.into());
        }
        
        // transfer of money from the fundraiser account to personal wallet
        **campaign.to_account_info().try_borrow_mut_lamports()? -= amount;
        **user.to_account_info().try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    
    pub fn donate(ctx: Context<Donate>, amount: u64) -> Result<()> {
        // create a money transfer slip
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.user.key(),           // from my wallet
            &ctx.accounts.campaign.key(),       // to the fundraiser account
            amount                              // how much we want to donate
        );

        // execute the transfer
        anchor_lang::solana_program::program::invoke (
            &ix,
            &[
                ctx.accounts.user.to_account_info(),
                ctx.accounts.campaign.to_account_info()
            ]
        )?;
        // update the donation counter
        (&mut ctx.accounts.campaign).amount_donated += amount;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(init, payer=user, space=8 + 32 + 200 + 200 + 8, seeds=[b"campaign"], bump)] // create a new fundraiser account, person starts pay the setup fee, reserve this much storage space, give it a unique ID
    pub campaign : Account<'info, Campaign>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub campaign: Account<'info, Campaign>,
    #[account(mut)]
    pub user: Signer<'info>
}

#[derive(Accounts)]
pub struct Donate<'info> {
    #[account(mut)]
    pub campaign: Account<'info, Campaign>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>
}
#[account]
pub struct Campaign {
    pub admin: Pubkey,
    pub name: String, 
    pub description: String,
    pub amount_donated: u64,
}