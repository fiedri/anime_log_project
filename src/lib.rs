use anchor_lang::prelude::*;

declare_id!("Adk9Y8Y3nrgfLLW2TiGp8UchNBuhA4YwuKRhsKNCZWJg");

#[program]
pub mod my_anime_log {
    use super::*;

    pub fn init_log(ctx: Context<NewLog>) -> Result<()> {
        let owner_id: Pubkey = ctx.accounts.owner.key();
        let animes: Vec<Anime> = Vec::new();

        ctx.accounts.animelog.set_inner(Animelog {
            owner: owner_id,
            animes,
        });
        msg!("Registro de Anime inicializado para el owner: {}", owner_id);
        Ok(())
    }

    pub fn agregar_anime(
    ctx: Context<NewAnime>,
    title: String,
    score: u8,
    status: Status,
    tipo: Types,
) -> Result<()> {
    require!(ctx.accounts.animelog.animes.len() < 20, Errores::MaxAnimesReached);
    require!(score >= 1 && score <= 10, Errores::ScoreInvalid);
    require!(!title.is_empty(), Errores::EmptyTitle);
    
    let log = &mut ctx.accounts.animelog;
    
    
    msg!(">>> ANTES DEL PUSH - Total animes: {}", log.animes.len());
    msg!(">>> Título a agregar: {}", title);
    
    let new_anime = Anime {
        title: title.clone(),
        score,
        status,
        tipo,
    };
    
    log.animes.push(new_anime);
    
    
    msg!(">>> DESPUÉS DEL PUSH - Total animes: {}", log.animes.len());
    
    msg!("Anime añadido con exito");
    Ok(())
}

    pub fn ver_animes(ctx: Context<NewAnime>, status_filter: Option<Status>) -> Result<()> {
        let animelog = &ctx.accounts.animelog;

        match status_filter {
            Some(status_buscado) => {
                let filtrados: Vec<&Anime> = animelog
                    .animes
                    .iter()
                    .filter(|a| a.status == status_buscado)
                    .collect();

                msg!("Mostrando animes con estado {:?}: {:#?}", status_buscado, filtrados);
            }
            None => {
                msg!("Mostrando todos los animes del registro: {:#?}", animelog.animes);
            }
        }
        Ok(())
    }

    pub fn actualizar_estado(
        ctx: Context<NewAnime>,
        title: String,
        new_status: Status,
    ) -> Result<()> {
        let log = &mut ctx.accounts.animelog;

        let anime = log.animes.iter_mut().find(|a| a.title == title);

        match anime {
            Some(anime_encontrado) => {
                let estado_anterior = anime_encontrado.status.clone();
                anime_encontrado.status = new_status.clone();

                msg!("Actualización exitosa del anime: {}", title);
                msg!("Estado anterior: {:?} -> Nuevo estado: {:?}", estado_anterior, new_status);
                Ok(())
            }
            None => {
                Err(Errores::NonExistingAnime.into())
            }
        }
    }

    pub fn eliminar_anime(ctx: Context<NewAnime>, title: String) -> Result<()> {
        let log = &mut ctx.accounts.animelog;
        let longitud_inicial = log.animes.len();

        log.animes.retain(|anime| anime.title != title);

        if log.animes.len() == longitud_inicial {
            return Err(Errores::NonExistingAnime.into());
        }
        msg!("Anime '{}' eliminado del registro. Total animes: {}", title, log.animes.len());
        Ok(())
    }
}

#[error_code]
pub enum Errores {
    #[msg("Error, Score invalido debe estar entre 1 y 10")]
    ScoreInvalid,
    #[msg("Error, Titulo vacio")]
    EmptyTitle,
    #[msg("El anime no existe")]
    NonExistingAnime,
    #[msg("Error, no eres el propietario del log que deseas modificar")]
    NoEresElOwner,
    #[msg("Error, has alcanzado el máximo de 20 animes")]
    MaxAnimesReached,
}

#[account]
#[derive(InitSpace)]
pub struct Animelog {
    pub owner: Pubkey,
    #[max_len(20)]
    pub animes: Vec<Anime>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Anime {
    #[max_len(60)]
    pub title: String,
    pub score: u8,
    pub status: Status,
    pub tipo: Types,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub enum Status {
    Watching,
    Watched,
    PlanToWatch,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub enum Types {
    Donghua,
    Aeni,
    Anime,
}

#[derive(Accounts)]
pub struct NewLog<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Animelog::INIT_SPACE,
        seeds = [b"animelog", owner.key().as_ref()],
        bump
    )]
    pub animelog: Account<'info, Animelog>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct NewAnime<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"animelog", owner.key().as_ref()],
        bump,
        has_one = owner @ Errores::NoEresElOwner 
    )]
    pub animelog: Account<'info, Animelog>,
}
