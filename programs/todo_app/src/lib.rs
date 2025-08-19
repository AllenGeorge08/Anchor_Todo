use anchor_lang::prelude::*;

declare_id!("9cKRwTZEKkhUVNAtunXu4ge7eqfi52nYEGpz4FXPjtSS");

#[program]
pub mod todo_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    // Creating task
    pub fn create_task(ctx: Context<CreateTask>, content: String) -> Result<()> {
        let task_account = &mut ctx.accounts.task; //Task is an account bcz we have to store it on-chain
        task_account.author = ctx.accounts.user.key();
        task_account.content = content;
        task_account.completed = false;
        Ok(())
    }
    

    pub fn mark_done(ctx: Context<MarkDone>) -> Result<()> {
        require_eq!(ctx.accounts.task.author, ctx.accounts.author.key());  //.key() because we are comparing a Signer to a Pubkey
        let task_account = &mut ctx.accounts.task;
        task_account.completed = true;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
}

// These are not PDA's these are normal accounts...Random ones created by anchor
#[derive(Accounts)]
pub struct CreateTask<'info> {
    #[account(init,payer=user,space=8 + Task::MAX_SIZE)]
    pub task: Account<'info, Task>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

//Without the #[account] thing it's just a regular struct , can't live on-chain...Costs rent to maintain..
//With this account thing the struct data persists oon-chain permanently (until the account is closed)..Haha!..
#[account]
pub struct Task {
    pub author: Pubkey,
    pub content: String,
    pub completed: bool,
}

#[derive(Accounts)]
pub struct MarkDone<'info> {
    #[account(mut,has_one = author)]
    pub task: Account<'info, Task>,
    pub author: Signer<'info>,
}

impl Task {
    // Anchor requires us to allocate space manually
    pub const MAX_SIZE: usize = 32 + (4 + 280) + 1;
    // 32 bytes for Pubkey
    // String: 4 bytes prefix + up to 280 chars
    // bool = 1
}
