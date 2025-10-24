#[cfg(test)]
mod tests {
    use {
        anchor_lang::{
            prelude::*, solana_program::native_token::LAMPORTS_PER_SOL, InstructionData,
        },
        litesvm::LiteSVM,
        solana_instruction::Instruction,
        solana_keypair::Keypair,
        solana_message::Message,
        solana_pubkey::Pubkey,
        solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID,
        solana_signer::Signer,
        solana_transaction::Transaction,
        std::{ path::PathBuf, vec},
    };

    static PROGRAM_ID: Pubkey = crate::ID;

    fn setup() -> (LiteSVM, Keypair, Keypair) {
        // Initialize LiteSVM and payer
        let mut program = LiteSVM::new();
        let creator = Keypair::new();
        let user = Keypair::new();

        // Airdrop some SOL to the payer keypair
        program
            .airdrop(&creator.pubkey(), 10 * LAMPORTS_PER_SOL)
            .expect("Failed to airdrop SOL to creator");

        program
            .airdrop(&user.pubkey(), 10 * LAMPORTS_PER_SOL)
            .expect("Failed to airdrop SOL to user");

        // Load program SO file
        let so_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/deploy/fundraiser_program.so");

        let program_data = std::fs::read(so_path).expect("Failed to read program SO file");

        program.add_program(PROGRAM_ID, &program_data);

        (program, creator, user)
    }

    #[test]
    fn test_initialize_fundraiser() {
        let (mut svm, creator, contributor) = setup();

        let (fundraiser_pda, fundraiser_bump) =
            Pubkey::find_program_address(&[b"fundraiser", creator.pubkey().as_ref()], &PROGRAM_ID);

        let (vault, vault_bump) =
            Pubkey::find_program_address(&[b"vault", fundraiser_pda.as_ref()], &PROGRAM_ID);

        let goal_amount = 10 * LAMPORTS_PER_SOL;

        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::InitializeFundraiser {
                goal_amount,
                duration_in_days: 5,
            }
            .data(),
        };

        let message = Message::new(&[ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Initialize fundraiser tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let data = crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
            .unwrap();

        assert!(
            fundraiser_ac_info.data.len() > 0,
            "Fundraiser account data should not be empty"
        );
        assert_eq!(data.creator, creator.pubkey(), "Creator doesn't match");
        assert_eq!(data.goal_amount, goal_amount, "Goal amount doesn't match");
        assert_eq!(data.amount_raised, 0, "Amount raised should be zero");
        assert_eq!(
            data.state_bump, fundraiser_bump,
            "Fund raiser bump doesn't match"
        );
        assert_eq!(data.vault_bump, vault_bump, "Vault bump doesn't match");

        assert!(
            data.deadline > data.created_at,
            "Deadline should be greater than the created time"
        );
    }

    #[test]
    fn test_contribute_ix() {
        let (mut svm, creator, contributor) = setup();

        let (fundraiser_pda, fundraiser_bump) =
            Pubkey::find_program_address(&[b"fundraiser", creator.pubkey().as_ref()], &PROGRAM_ID);

        let (vault, vault_bump) =
            Pubkey::find_program_address(&[b"vault", fundraiser_pda.as_ref()], &PROGRAM_ID);

        let goal_amount = 10 * LAMPORTS_PER_SOL;

        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::InitializeFundraiser {
                goal_amount,
                duration_in_days: 5,
            }
            .data(),
        };

        let message = Message::new(&[ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Initialize fundraiser tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let data = crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
            .unwrap();

        assert!(
            fundraiser_ac_info.data.len() > 0,
            "Fundraiser account data should not be empty"
        );
        assert_eq!(data.creator, creator.pubkey(), "Creator doesn't match");
        assert_eq!(data.goal_amount, goal_amount, "Goal amount doesn't match");
        assert_eq!(data.amount_raised, 0, "Amount raised should be zero");
        assert_eq!(
            data.state_bump, fundraiser_bump,
            "Fund raiser bump doesn't match"
        );
        assert_eq!(data.vault_bump, vault_bump, "Vault bump doesn't match");

        assert!(
            data.deadline > data.created_at,
            "Deadline should be greater than the created time"
        );

        let (contributor_pda, _contributor_bump) = Pubkey::find_program_address(
            &[b"contributor", contributor.pubkey().as_ref()],
            &PROGRAM_ID,
        );

        let contribute_amount = 2 * LAMPORTS_PER_SOL;

        let contribute_ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new(contributor.pubkey(), true),
                AccountMeta::new(contributor_pda, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::Contribute {
                amount: contribute_amount,
            }
            .data(),
        };

        let message = Message::new(&[contribute_ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator, &contributor], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Contribute tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let contribute_ac_info = svm.get_account(&contributor_pda).unwrap();

        let data =
            crate::state::Contributor::try_deserialize(&mut contribute_ac_info.data.as_ref())
                .unwrap();

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let fundraiser_data =
            crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
                .unwrap();
        let vault_balance = svm.get_balance(&vault).unwrap();

        assert_eq!(data.amount, contribute_amount, "Amount should match");
        assert!(
            contribute_ac_info.data.len() > 0,
            "Contributor account should not be empty"
        );

        assert_eq!(
            fundraiser_data.amount_raised, contribute_amount,
            "amount raised should match contribute amount"
        );

        assert!(
            vault_balance > contribute_amount,
            "should be more than contribute amount(rent exempt)"
        )
    }

    #[test]
    fn test_claim_funds_ix() {
        let (mut svm, creator, contributor) = setup();

        let (fundraiser_pda, fundraiser_bump) =
            Pubkey::find_program_address(&[b"fundraiser", creator.pubkey().as_ref()], &PROGRAM_ID);

        let (vault, vault_bump) =
            Pubkey::find_program_address(&[b"vault", fundraiser_pda.as_ref()], &PROGRAM_ID);

        let goal_amount = 7 * LAMPORTS_PER_SOL;

        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::InitializeFundraiser {
                goal_amount,
                duration_in_days: 5,
            }
            .data(),
        };

        let message = Message::new(&[ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Initialize fundraiser tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let data = crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
            .unwrap();

        assert!(
            fundraiser_ac_info.data.len() > 0,
            "Fundraiser account data should not be empty"
        );
        assert_eq!(data.creator, creator.pubkey(), "Creator doesn't match");
        assert_eq!(data.goal_amount, goal_amount, "Goal amount doesn't match");
        assert_eq!(data.amount_raised, 0, "Amount raised should be zero");
        assert_eq!(
            data.state_bump, fundraiser_bump,
            "Fund raiser bump doesn't match"
        );
        assert_eq!(data.vault_bump, vault_bump, "Vault bump doesn't match");

        assert!(
            data.deadline > data.created_at,
            "Deadline should be greater than the created time"
        );

        let (contributor_pda, _contributor_bump) = Pubkey::find_program_address(
            &[b"contributor", contributor.pubkey().as_ref()],
            &PROGRAM_ID,
        );

        let contribute_amount = 8 * LAMPORTS_PER_SOL;

        let contribute_ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new(contributor.pubkey(), true),
                AccountMeta::new(contributor_pda, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::Contribute {
                amount: contribute_amount,
            }
            .data(),
        };

        let message = Message::new(&[contribute_ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator, &contributor], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Contribute tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let contribute_ac_info = svm.get_account(&contributor_pda).unwrap();

        let data =
            crate::state::Contributor::try_deserialize(&mut contribute_ac_info.data.as_ref())
                .unwrap();

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let fundraiser_data =
            crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
                .unwrap();
        let vault_balance = svm.get_balance(&vault).unwrap();

        assert_eq!(data.amount, contribute_amount, "Amount should match");
        assert!(
            contribute_ac_info.data.len() > 0,
            "Contributor account should not be empty"
        );

        assert_eq!(
            fundraiser_data.amount_raised, contribute_amount,
            "amount raised should match contribute amount"
        );

        assert!(
            vault_balance > contribute_amount,
            "should be more than contribute amount(rent exempt)"
        );

        let creator_balance_before = svm.get_balance(&creator.pubkey()).unwrap();

        let mut clock = svm.get_sysvar::<Clock>();

        clock.unix_timestamp += 500000; //more than 5 days

        svm.set_sysvar::<Clock>(&clock);

        let current_slot = svm.get_sysvar::<Clock>().slot;

        svm.warp_to_slot(current_slot + 10);

        let claim_ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::ClaimFunds {}.data(),
        };

        let message = Message::new(&[claim_ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Claim tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let creator_balance = svm.get_balance(&creator.pubkey()).unwrap();

        let fundraiser_account = svm.get_account(&fundraiser_pda).unwrap();

        assert!(
            fundraiser_account.data.is_empty(),
            "fundraiser pda should be empty"
        );

        assert!(
            creator_balance >= Some(creator_balance_before + 8 * LAMPORTS_PER_SOL).unwrap(),
            "creator should get the claim amount"
        )
    }

    #[test]
    fn test_refund_ix() {
        let (mut svm, creator, contributor) = setup();

        let (fundraiser_pda, fundraiser_bump) =
            Pubkey::find_program_address(&[b"fundraiser", creator.pubkey().as_ref()], &PROGRAM_ID);

        let (vault, vault_bump) =
            Pubkey::find_program_address(&[b"vault", fundraiser_pda.as_ref()], &PROGRAM_ID);

        let goal_amount = 10 * LAMPORTS_PER_SOL;

        let ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::InitializeFundraiser {
                goal_amount,
                duration_in_days: 5,
            }
            .data(),
        };

        let message = Message::new(&[ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Initialize fundraiser tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let data = crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
            .unwrap();

        assert!(
            fundraiser_ac_info.data.len() > 0,
            "Fundraiser account data should not be empty"
        );
        assert_eq!(data.creator, creator.pubkey(), "Creator doesn't match");
        assert_eq!(data.goal_amount, goal_amount, "Goal amount doesn't match");
        assert_eq!(data.amount_raised, 0, "Amount raised should be zero");
        assert_eq!(
            data.state_bump, fundraiser_bump,
            "Fund raiser bump doesn't match"
        );
        assert_eq!(data.vault_bump, vault_bump, "Vault bump doesn't match");

        assert!(
            data.deadline > data.created_at,
            "Deadline should be greater than the created time"
        );

        let (contributor_pda, _contributor_bump) = Pubkey::find_program_address(
            &[b"contributor", contributor.pubkey().as_ref()],
            &PROGRAM_ID,
        );

        let contribute_amount = 2 * LAMPORTS_PER_SOL;

        let contribute_ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new(contributor.pubkey(), true),
                AccountMeta::new(contributor_pda, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::Contribute {
                amount: contribute_amount,
            }
            .data(),
        };

        let message = Message::new(&[contribute_ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator, &contributor], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Contribute tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let contribute_ac_info = svm.get_account(&contributor_pda).unwrap();

        let data =
            crate::state::Contributor::try_deserialize(&mut contribute_ac_info.data.as_ref())
                .unwrap();

        let fundraiser_ac_info = svm.get_account(&fundraiser_pda).unwrap();

        let fundraiser_data =
            crate::state::Fundraiser::try_deserialize(&mut fundraiser_ac_info.data.as_ref())
                .unwrap();
        let vault_balance = svm.get_balance(&vault).unwrap();

        assert_eq!(data.amount, contribute_amount, "Amount should match");
        assert!(
            contribute_ac_info.data.len() > 0,
            "Contributor account should not be empty"
        );

        assert_eq!(
            fundraiser_data.amount_raised, contribute_amount,
            "amount raised should match contribute amount"
        );

        assert!(
            vault_balance > contribute_amount,
            "should be more than contribute amount(rent exempt)"
        );

        let mut clock = svm.get_sysvar::<Clock>();
        clock.unix_timestamp += 518400; // Add 5 days
        svm.set_sysvar::<Clock>(&clock);

        // warping to a new slot for getting a new blockhash
        let current_slot = svm.get_sysvar::<Clock>().slot;
        svm.warp_to_slot(current_slot + 10);

        msg!("\n\nclock advanced by 5 days for testing refund ix");

        let contributor_balance_before = svm.get_balance(&contributor.pubkey());
        let creator_balance_before = svm.get_balance(&creator.pubkey());

        let refund_ix = Instruction {
            program_id: PROGRAM_ID,
            accounts: vec![
                AccountMeta::new(creator.pubkey(), true),
                AccountMeta::new(fundraiser_pda, false),
                AccountMeta::new(vault, false),
                AccountMeta::new(contributor.pubkey(), false),
                AccountMeta::new(contributor_pda, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            ],
            data: crate::instruction::Refund {}.data(),
        };

        let message = Message::new(&[refund_ix], Some(&creator.pubkey()));

        let tx = Transaction::new(&[&creator], message, svm.latest_blockhash());

        let tx_md = svm.send_transaction(tx).unwrap();

        msg!("\n\n Refund tx sucessfull");
        msg!("CUs Consumed: {}", tx_md.compute_units_consumed);
        msg!("Tx Signature: {}", tx_md.signature);

        let contributor_balance = svm.get_balance(&contributor.pubkey());
        let vault_balance = svm.get_balance(&vault);
        let creator_balance = svm.get_balance(&creator.pubkey());

        let contributor_ac = svm.get_account(&contributor_pda).unwrap();

        assert!(
            contributor_ac.data.is_empty(),
            "contributor pda should be empty "
        );
        assert_eq!(
            contributor_ac.lamports, 0,
            "contributor pda lamports should be 0"
        );

        assert!(
            contributor_balance > contributor_balance_before,
            "contributor balance should be increased"
        ); //10 SOL airdropped -> 2 SOL contributed

        assert!(
            vault_balance < Some(2 * LAMPORTS_PER_SOL),
            "vault balance should be reduced"
        );

        assert!(
            creator_balance > creator_balance_before,
            "creator balance should be increased(rent from closure)"
        );
    }
}
