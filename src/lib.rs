use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::invoke_signed,
    pubkey::Pubkey,
    system_instruction::create_account,
    system_program::ID as SYSTEM_PROGRAM_ID,
};


entrypoint!(process_instructions);
pub fn process_instructions(
    program_id: &Pubkey,
    accounts : &[AccountInfo],
    instruction_data: &[u8],
)-> ProgramResult {
    msg!("Processing instructions in the program");
    
    let iter = &mut accounts.iter();
    let payer_account = next_account_info(iter)?;
    let pda_account = next_account_info(iter)?;
    let payer_pubkey = payer_account.key;
    let system_program = next_account_info(iter)?;

    let (pda,bump) = Pubkey::find_program_address(&[
        b"God Is Everywhere",payer_pubkey.as_ref()
    ], program_id);

    let ix = create_account(
        &payer_account.key,
        &pda,
        1000000000,
        4,
        &SYSTEM_PROGRAM_ID
    );
    let signer_seeds = &[b"God Is Everywhere",payer_pubkey.as_ref(),&[bump]];
    invoke_signed(&ix, accounts, &[signer_seeds]);

    Ok(())


}