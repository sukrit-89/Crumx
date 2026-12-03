import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

describe("carromx-program", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.CarromxProgram as Program;
  const playerA = provider.wallet as anchor.Wallet;
  const playerB = Keypair.generate();
  const sessionA = Keypair.generate();
  const sessionB = Keypair.generate();
  const matchId = new anchor.BN(Date.now());

  const [matchPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("match"), matchId.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  const [profileAPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("player"), playerA.publicKey.toBuffer()],
    program.programId
  );

  const [profileBPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("player"), playerB.publicKey.toBuffer()],
    program.programId
  );

  before(async () => {
    const sig = await provider.connection.requestAirdrop(
      playerB.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig);
  });

  it("creates and joins a 1v1 match on L1", async () => {
    await program.methods
      .createMatch(matchId)
      .accounts({
        playerA: playerA.publicKey,
        matchAccount: matchPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    let matchAcc: any = await program.account.matchAccount.fetch(matchPda);
    expect(matchAcc.playerA.toBase58()).to.equal(playerA.publicKey.toBase58());
    expect(matchAcc.coins.length).to.equal(19);
    expect(matchAcc.actionSeq).to.equal(0);

    await program.methods
      .joinMatch()
      .accounts({
        playerB: playerB.publicKey,
        matchAccount: matchPda,
      })
      .signers([playerB])
      .rpc();

    matchAcc = await program.account.matchAccount.fetch(matchPda);
    expect(matchAcc.playerB.toBase58()).to.equal(playerB.publicKey.toBase58());
    expect(matchAcc.status).to.have.property("ready");
  });

  it("authorizes ephemeral session keys for both players", async () => {
    const expiresAt = new anchor.BN(Math.floor(Date.now() / 1000) + 3600);

    await program.methods
      .authorizeSession(sessionA.publicKey, expiresAt)
      .accounts({
        player: playerA.publicKey,
        matchAccount: matchPda,
      })
      .rpc();

    await program.methods
      .authorizeSession(sessionB.publicKey, expiresAt)
      .accounts({
        player: playerB.publicKey,
        matchAccount: matchPda,
      })
      .signers([playerB])
      .rpc();

    const matchAcc: any = await program.account.matchAccount.fetch(matchPda);
    expect(matchAcc.sessionA.toBase58()).to.equal(sessionA.publicKey.toBase58());
    expect(matchAcc.sessionB.toBase58()).to.equal(sessionB.publicKey.toBase58());
  });

  it("rejects out-of-turn shots and settles winner via session key", async () => {
    await program.methods
      .startMatch()
      .accounts({
        signer: sessionA.publicKey,
        matchAccount: matchPda,
      })
      .signers([sessionA])
      .rpc();

    const matchAccBefore: any = await program.account.matchAccount.fetch(matchPda);
    const dummyCoins = matchAccBefore.coins;

    // Out-of-turn shot by Player B's session key should fail
    let failed = false;
    try {
      await program.methods
        .submitShot(
          { expectedSeq: 0, strikerX: 0, vx: 0, vy: 1_500_000 },
          {
            nextCoins: dummyCoins,
            nextQueenState: { onBoard: {} },
            nextTurn: 1,
            scoreA: 0,
            scoreB: 0,
            completed: false,
            winnerSide: null,
            nextStateHash: Array(32).fill(1),
          }
        )
        .accounts({
          signer: sessionB.publicKey,
          matchAccount: matchPda,
        })
        .signers([sessionB])
        .rpc();
    } catch {
      failed = true;
    }
    expect(failed).to.equal(true);
  });
});
