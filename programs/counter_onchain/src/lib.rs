use anchor_lang::prelude::*;
use std::ops::DerefMut;


declare_id!("CFULHP7ys9N32Q7FwafGPA9VZm1F7qb8jkjvRgD1esGW");


#[program]
pub mod counter {
    use super::*;
    // created the initialize function and make it has all access to the initialize struct by using
    // the context as the parametre, and make the output returns nothing upun success   
    pub fn initialize(ctx:Context<Initialize>) -> Result<()>{
        // to modify the data account we import a mutable reference of the counter field in the
        // context 
        let counter = ctx.accounts.counter.deref_mut();
        //this is how to change the bump value of any pda accounts which makes sure that them
        //accounts adresses are unique and secure 
        let bump = ctx.bumps.counter;

        *counter = Counter {
            authority: *ctx.accounts.authority.key,
            count:0, 
            bump,
        };
        Ok(())
    }
    // creating the increment function that adds to the referenced Counter account inside the Increment struct 
    pub fn increment(ctx:Context<Increment>) -> Result<()>{
        // making sure the pubkey of the user matches before using this function 
        require_keys_eq!(
            ctx.accounts.authority.key(),
            ctx.accounts.counter.authority,
            ErrorCode::Unauthorized
        );
        ctx.accounts.counter.count += 1; 
    }
} 


//created a data account called Counter 
#[account]
pub struct Counter{
    // the program is the one able to modify it 
    pub authority:Pubkey,
    // this field for storing the count value 
    pub count:u64,
    // this to make sure that the address 
    pub bump:u8
}
// added the feature of the size of the account 
impl Counter{
    pub const SIZE: usize = 8 + 32 + 8 + 1 ;
}

// the accounts context is for initializng the counter account (
//has an account called counter 
#[derive(Accounts)]
// initialize the data accounte 
pub struct Initialize<'info>{
    #[account(
        init, 
        payer = authority,
        space = Counter::SIZE,
        seeds =[b"counter"],
        bump 
    )]
    // import the counter account to the initiazeing struct (context) and make it live aslong as
    // initialize exists  
    counter: Account<'info,Counter>,

    #[account(mut)]
    authority : Signer<'info>, 
    pub system_program: Program<'info,System>, 
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut,
        seeds = [b"counter"],
        bump = counter.bump
    )]
    //1st attribute
    counter:Account<'info,Counter>,
    //2nd attribute 
    authority:Signer<'info>,
}

#[error_code]
pub enum ErrorCode{
    #[msg("you are not authorized")]
    Unauthorized,
}
