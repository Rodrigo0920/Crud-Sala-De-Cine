use anchor_lang::prelude::*;

declare_id!("BA2hrJGMkZa1bXtZKdQi8FWdtHDQJtjoupfgTp5qorf5");

#[program]
pub mod sala_cine {
    use super::*;

    // Crear sala
    pub fn crear_sala(ctx: Context<CrearSala>, precio: u64) -> Result<()> {

        let sala = &mut ctx.accounts.sala;

        sala.owner = ctx.accounts.owner.key();
        sala.precio = precio;
        sala.ventas = 0;

        // 10x10 = 100 asientos
        sala.asientos = vec![0; 100];

        sala.bump = ctx.bumps.sala;

        Ok(())
    }

    // Reservar asiento
    pub fn reservar_asiento(
        ctx: Context<ModificarAsiento>,
        fila: u8,
        columna: u8,
    ) -> Result<()> {

        require!(fila < 10 && columna < 10, ErrorCode::AsientoInvalido);

        let sala = &mut ctx.accounts.sala;

        let index = (fila as usize) * 10 + columna as usize;

        if sala.asientos[index] == 1 {
            return Err(ErrorCode::AsientoOcupado.into());
        }

        sala.asientos[index] = 1;
        sala.ventas += 1;

        Ok(())
    }

    // Cancelar reserva
    pub fn cancelar_reserva(
        ctx: Context<ModificarAsiento>,
        fila: u8,
        columna: u8,
    ) -> Result<()> {

        require!(fila < 10 && columna < 10, ErrorCode::AsientoInvalido);

        let sala = &mut ctx.accounts.sala;

        let index = (fila as usize) * 10 + columna as usize;

        if sala.asientos[index] == 0 {
            return Err(ErrorCode::AsientoLibre.into());
        }

        sala.asientos[index] = 0;
        sala.ventas -= 1;

        Ok(())
    }

    // Actualizar precio
    pub fn actualizar_precio(
        ctx: Context<ActualizarSala>,
        nuevo_precio: u64
    ) -> Result<()> {

        let sala = &mut ctx.accounts.sala;

        sala.precio = nuevo_precio;

        msg!("Precio actualizado: {}", nuevo_precio);

        Ok(())
    }

    // Ver reporte
    pub fn reporte_ventas(ctx: Context<VerSala>) -> Result<()> {

        let sala = &ctx.accounts.sala;

        let total = sala.ventas * sala.precio;

        msg!("Boletos vendidos: {}", sala.ventas);
        msg!("Precio boleto: {}", sala.precio);
        msg!("Ganancia total: {}", total);

        Ok(())
    }

    // Ver mapa de asientos
    pub fn ver_sala(ctx: Context<VerSala>) -> Result<()> {

        let sala = &ctx.accounts.sala;

        msg!("Mapa de asientos:");

        for fila in 0..10 {

            let mut fila_string = String::new();

            for col in 0..10 {

                let index = fila * 10 + col;

                if sala.asientos[index] == 1 {
                    fila_string.push_str("[X]");
                } else {
                    fila_string.push_str("[ ]");
                }
            }

            msg!("{}", fila_string);
        }

        Ok(())
    }
}

#[account]
pub struct SalaCine {

    pub owner: Pubkey,
    pub precio: u64,
    pub ventas: u64,
    pub asientos: Vec<u8>,
    pub bump: u8,
}

#[derive(Accounts)]
pub struct CrearSala<'info> {

    #[account(
        init,
        payer = owner,
        space = 8 + 2000,
        seeds = [b"sala", owner.key().as_ref()],
        bump
    )]
    pub sala: Account<'info, SalaCine>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ModificarAsiento<'info> {

    #[account(
        mut,
        seeds = [b"sala", owner.key().as_ref()],
        bump = sala.bump,
        has_one = owner
    )]
    pub sala: Account<'info, SalaCine>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct ActualizarSala<'info> {

    #[account(
        mut,
        seeds = [b"sala", owner.key().as_ref()],
        bump = sala.bump,
        has_one = owner
    )]
    pub sala: Account<'info, SalaCine>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerSala<'info> {

    #[account(
        seeds = [b"sala", owner.key().as_ref()],
        bump = sala.bump
    )]
    pub sala: Account<'info, SalaCine>,

    pub owner: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {

    #[msg("El asiento ya está ocupado")]
    AsientoOcupado,

    #[msg("El asiento ya está libre")]
    AsientoLibre,

    #[msg("Fila o columna inválida")]
    AsientoInvalido,
}