// No imports needed: web3, anchor, pg are globally available

describe("my_anime_log", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MyAnimeLog;
  const owner = provider.wallet.publicKey;

  const [animelogPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("animelog"), owner.toBuffer()],
    program.programId
  );

  it("DEBUG: Ver logs del programa", async () => {
    console.log("\n🔍 VERIFICANDO QUE EL PROGRAMA ESTÁ ACTUALIZADO");
    
    // 1. Mostrar ID del programa
    console.log("Program ID:", program.programId.toString());
    
    // 2. Ver estado inicial
    let log = await program.account.animelog.fetch(animelogPda);
    console.log("\n📋 Animes antes:", log.animes.map(a => a.title));

    // 3. Agregar anime con título único
    const titulo = "DEBUG_ANIME_" + Date.now();
    console.log("\n📝 Agregando:", titulo);
    
    try {
      const tx = await program.methods
        .agregarAnime(titulo, 7, { watching: {} }, { anime: {} })
        .accounts({ owner, animelog: animelogPda })
        .rpc();
      
      console.log("✅ Transacción:", tx);
      
      // 4. Buscar la transacción para ver los logs
      const txInfo = await provider.connection.getParsedTransaction(tx, {
        commitment: "confirmed",
        maxSupportedTransactionVersion: 0
      });
      
      if (txInfo && txInfo.meta && txInfo.meta.logMessages) {
        console.log("\n📜 LOGS DEL PROGRAMA:");
        txInfo.meta.logMessages.forEach(log => {
          if (log.includes(">>>")) {
            console.log("  " + log);
          }
        });
      }
      
    } catch (err) {
      console.log("❌ Error:", err);
    }

    // 5. Ver estado después
    log = await program.account.animelog.fetch(animelogPda);
    console.log("\n📋 Animes después:", log.animes.map(a => a.title));
    
    // 6. Buscar el anime
    const encontrado = log.animes.find(a => a.title === titulo);
    if (encontrado) {
      console.log("✅ ANIME ENCONTRADO!");
    } else {
      console.log("❌ ANIME NO ENCONTRADO");
    }
  });
});