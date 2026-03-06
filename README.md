🎬 Sala de Cine en Solana (Anchor Program)

Programa de smart contract en Solana desarrollado con Anchor que simula la gestión de una sala de cine con reservas de asientos.

Permite:

Crear una sala de cine

Reservar asientos

Cancelar reservas

Actualizar precio de boletos

Ver reporte de ventas

Visualizar el mapa de asientos

La sala tiene un mapa de 10x10 (100 asientos).

📦 Tecnologías utilizadas

🦀 Rust

⚓ Anchor Framework

☀️ Solana

🧾 Program Derived Addresses (PDA)

🧠 Concepto

Cada sala se guarda en una cuenta de Solana llamada:

SalaCine

Contiene:

dueño de la sala

precio del boleto

número de ventas

mapa de asientos

bump del PDA

Los asientos se guardan en un vector:

Vec<u8>

Donde:

0 = asiento libre
1 = asiento reservado
🪑 Estructura de asientos

La sala tiene 100 asientos organizados en una matriz 10x10.

Ejemplo visual:

[ ][ ][X][ ][ ]
[X][X][ ][ ][ ]
[ ][ ][ ][X][ ]

[ ] = asiento libre

[X] = asiento ocupado

🗂 Estructura del programa
programs/
 └── sala_cine/
      ├── src/
      │    └── lib.rs
      └── Cargo.toml
📊 Estructura de la cuenta
pub struct SalaCine {
    pub owner: Pubkey,
    pub precio: u64,
    pub ventas: u64,
    pub asientos: Vec<u8>,
    pub bump: u8,
}
⚙️ Instrucciones del programa
🎬 Crear sala

Crea una nueva sala de cine.

crear_sala(precio)

Inicializa:

owner

precio

ventas = 0

100 asientos libres

🎟 Reservar asiento

Reserva un asiento específico.

reservar_asiento(fila, columna)

Condiciones:

fila < 10

columna < 10

asiento debe estar libre

Acciones:

marca asiento como ocupado

aumenta ventas

❌ Cancelar reserva

Cancela la reserva de un asiento.

cancelar_reserva(fila, columna)

Condiciones:

asiento debe estar ocupado

Acciones:

libera asiento

reduce ventas

💰 Actualizar precio

Permite al dueño actualizar el precio del boleto.

actualizar_precio(nuevo_precio)
📈 Reporte de ventas

Muestra:

boletos vendidos

precio del boleto

ganancia total

reporte_ventas()

Ganancia calculada:

ventas * precio
🪑 Ver sala

Imprime en logs el mapa completo de asientos.

ver_sala()

Ejemplo en logs:

[X][ ][ ][X][ ]
[ ][ ][X][ ][ ]
[ ][ ][ ][ ][X]
🔐 Seguridad

El programa usa:

PDA (Program Derived Address)
seeds = [b"sala", owner.key().as_ref()]

Esto asegura que cada dueño tenga una sala única.

Restricción de propietario
has_one = owner

Solo el dueño puede:

modificar asientos

cambiar precios

❗ Manejo de errores
AsientoOcupado
AsientoLibre
AsientoInvalido

Ejemplos:

intentar reservar un asiento ocupado

cancelar un asiento libre

usar filas o columnas inválidas

🚀 Deploy del programa
1️⃣ Compilar
anchor build
2️⃣ Deploy
anchor deploy
3️⃣ Ver logs
solana logs
🧪 Ejemplo de flujo

1️⃣ Crear sala

crear_sala(5 SOL)

2️⃣ Reservar asiento

reservar_asiento(2,3)

3️⃣ Reservar otro

reservar_asiento(2,4)

4️⃣ Ver sala

ver_sala()

5️⃣ Ver reporte

reporte_ventas()
