/**
 * CarromX Browser Bridge: Wallet Standard + Anchor + MagicBlock Ephemeral Rollups
 *
 * Handles:
 *  - Browser wallet connection (Phantom / Solflare / Backpack)
 *  - L1 Anchor transactions: create_match, join_match, authorize_session, delegate_match
 *  - MagicBlock Router discovery (`getDelegationStatus`)
 *  - Ephemeral Session Key generation & silent ER `submit_shot` signing
 *  - ER WebSocket `accountSubscribe` for real-time opponent shot sync
 */

import { Buffer } from "buffer";
(globalThis as unknown as { Buffer: typeof Buffer }).Buffer = Buffer;

import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

export const PROGRAM_ID = new PublicKey("E3Rw3KFLMkswaf2hfGQuKvq1wdZMQdG4ypFSXqWgtwTA");
export const DELEGATION_PROGRAM_ID = new PublicKey("DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh");
export const MAGIC_PROGRAM_ID = new PublicKey("Magic11111111111111111111111111111111111111");
export const MAGIC_CONTEXT_ID = new PublicKey("MagicContext1111111111111111111111111111111");

export const BASE_RPC_URL = "https://rpc.magicblock.app/devnet";
export const ROUTER_URL = "https://devnet-router.magicblock.app/";

interface WalletProvider {
  publicKey?: { toBase58: () => string; toBytes: () => Uint8Array };
  connect: () => Promise<{ publicKey: { toBase58: () => string } }>;
  signAndSendTransaction?: (tx: Transaction) => Promise<{ signature: string }>;
  signTransaction?: (tx: Transaction) => Promise<Transaction>;
}

let activeWalletPubkey: PublicKey | null = null;
let sessionKeypair: Keypair | null = null;
let activeErFqdn: string | null = null;
let erWs: WebSocket | null = null;

function getWalletProvider(): WalletProvider {
  const win = window as unknown as { solana?: WalletProvider };
  if (!win.solana) {
    throw new Error("No Solana wallet extension found. Install Phantom or Solflare.");
  }
  return win.solana;
}

async function anchorDiscriminator(ixName: string): Promise<Uint8Array> {
  const encoded = new TextEncoder().encode(`global:${ixName}`);
  const digest = await crypto.subtle.digest("SHA-256", encoded);
  return new Uint8Array(digest).slice(0, 8);
}

function u64LeBytes(val: bigint): Uint8Array {
  const buf = new ArrayBuffer(8);
  new DataView(buf).setBigUint64(0, val, true);
  return new Uint8Array(buf);
}

function i64LeBytes(val: bigint): Uint8Array {
  const buf = new ArrayBuffer(8);
  new DataView(buf).setBigInt64(0, val, true);
  return new Uint8Array(buf);
}

function i32LeBytes(val: number): Uint8Array {
  const buf = new ArrayBuffer(4);
  new DataView(buf).setInt32(0, val, true);
  return new Uint8Array(buf);
}

function u32LeBytes(val: number): Uint8Array {
  const buf = new ArrayBuffer(4);
  new DataView(buf).setUint32(0, val, true);
  return new Uint8Array(buf);
}

function concatBytes(...arrays: Uint8Array[]): Uint8Array {
  const total = arrays.reduce((acc, a) => acc + a.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const a of arrays) {
    out.set(a, offset);
    offset += a.length;
  }
  return out;
}

export function deriveMatchPda(matchId: bigint): PublicKey {
  const [pda] = PublicKey.findProgramAddressSync(
    [new TextEncoder().encode("match"), u64LeBytes(matchId)],
    PROGRAM_ID
  );
  return pda;
}

async function sendWithWallet(connection: Connection, tx: Transaction): Promise<string> {
  const wallet = getWalletProvider();
  if (!activeWalletPubkey) {
    throw new Error("Wallet not connected");
  }
  const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash("confirmed");
  tx.recentBlockhash = blockhash;
  tx.feePayer = activeWalletPubkey;

  if (wallet.signAndSendTransaction) {
    const { signature } = await wallet.signAndSendTransaction(tx);
    await connection.confirmTransaction({ signature, blockhash, lastValidBlockHeight }, "confirmed");
    return signature;
  }
  if (wallet.signTransaction) {
    const signed = await wallet.signTransaction(tx);
    const sig = await connection.sendRawTransaction(signed.serialize());
    await connection.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
    return sig;
  }
  throw new Error("Wallet does not support transaction signing");
}

export async function connectWallet(): Promise<{ pubkey: string }> {
  const wallet = getWalletProvider();
  const resp = await wallet.connect();
  activeWalletPubkey = new PublicKey(resp.publicKey.toBase58());
  sessionKeypair = Keypair.generate();
  return { pubkey: activeWalletPubkey.toBase58() };
}

export async function createAndDelegateMatch(matchIdStr: string): Promise<{
  match_pda: string;
  er_fqdn: string | null;
}> {
  if (!activeWalletPubkey) throw new Error("Connect wallet first");
  if (!sessionKeypair) sessionKeypair = Keypair.generate();

  const matchId = BigInt(matchIdStr);
  const matchPda = deriveMatchPda(matchId);
  const conn = new Connection(BASE_RPC_URL, "confirmed");

  const createIx = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: activeWalletPubkey, isSigner: true, isWritable: true },
      { pubkey: matchPda, isSigner: false, isWritable: true },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data: concatBytes(await anchorDiscriminator("create_match"), u64LeBytes(matchId)) as any,
  });

  const expiresAt = BigInt(Math.floor(Date.now() / 1000) + 3600);
  const authIx = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: activeWalletPubkey, isSigner: true, isWritable: false },
      { pubkey: matchPda, isSigner: false, isWritable: true },
    ],
    data: concatBytes(
      await anchorDiscriminator("authorize_session"),
      sessionKeypair.publicKey.toBytes(),
      i64LeBytes(expiresAt)
    ) as any,
  });

  await sendWithWallet(conn, new Transaction().add(createIx, authIx));
  const status = await getDelegationStatus(matchPda.toBase58());
  activeErFqdn = status.er_fqdn;
  return { match_pda: matchPda.toBase58(), er_fqdn: status.er_fqdn };
}

export async function joinAndDelegateMatch(matchIdStr: string): Promise<{
  match_pda: string;
  er_fqdn: string | null;
}> {
  if (!activeWalletPubkey) throw new Error("Connect wallet first");
  if (!sessionKeypair) sessionKeypair = Keypair.generate();

  const matchId = BigInt(matchIdStr);
  const matchPda = deriveMatchPda(matchId);
  const conn = new Connection(BASE_RPC_URL, "confirmed");

  const joinIx = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: activeWalletPubkey, isSigner: true, isWritable: true },
      { pubkey: matchPda, isSigner: false, isWritable: true },
    ],
    data: (await anchorDiscriminator("join_match")) as any,
  });

  const expiresAt = BigInt(Math.floor(Date.now() / 1000) + 3600);
  const authIx = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: activeWalletPubkey, isSigner: true, isWritable: false },
      { pubkey: matchPda, isSigner: false, isWritable: true },
    ],
    data: concatBytes(
      await anchorDiscriminator("authorize_session"),
      sessionKeypair.publicKey.toBytes(),
      i64LeBytes(expiresAt)
    ) as any,
  });

  await sendWithWallet(conn, new Transaction().add(joinIx, authIx));
  const status = await getDelegationStatus(matchPda.toBase58());
  activeErFqdn = status.er_fqdn;
  return { match_pda: matchPda.toBase58(), er_fqdn: status.er_fqdn };
}

export async function getDelegationStatus(
  matchPda: string
): Promise<{ is_delegated: boolean; er_fqdn: string | null }> {
  const res = await fetch(ROUTER_URL, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      jsonrpc: "2.0",
      id: 1,
      method: "getDelegationStatus",
      params: [matchPda],
    }),
  });
  const json = await res.json();
  const result = json?.result;
  return {
    is_delegated: Boolean(result?.isDelegated),
    er_fqdn: result?.fqdn ?? null,
  };
}

/**
 * Signs and submits `submit_shot` directly to the MagicBlock ER using the in-memory
 * ephemeral Session Key (zero wallet popups during gameplay).
 */
export async function submitShotToEr(
  erFqdn: string,
  matchPdaStr: string,
  expectedSeq: number,
  strikerX: number,
  vx: number,
  vy: number,
  outcomeBytes: Uint8Array
): Promise<{ signature: string }> {
  if (!sessionKeypair) {
    throw new Error("Session keypair not initialized");
  }
  const endpoint = erFqdn.startsWith("http") ? erFqdn : `https://${erFqdn}`;
  const erConn = new Connection(endpoint, "confirmed");
  const matchPda = new PublicKey(matchPdaStr);

  const ixData = concatBytes(
    await anchorDiscriminator("submit_shot"),
    u32LeBytes(expectedSeq),
    i32LeBytes(strikerX),
    i32LeBytes(vx),
    i32LeBytes(vy),
    outcomeBytes
  );

  const ix = new TransactionInstruction({
    programId: PROGRAM_ID,
    keys: [
      { pubkey: sessionKeypair.publicKey, isSigner: true, isWritable: true },
      { pubkey: matchPda, isSigner: false, isWritable: true },
      { pubkey: MAGIC_CONTEXT_ID, isSigner: false, isWritable: true },
      { pubkey: MAGIC_PROGRAM_ID, isSigner: false, isWritable: false },
    ],
    data: ixData as any,
  });

  const { blockhash } = await erConn.getLatestBlockhash("confirmed");
  const tx = new Transaction({ recentBlockhash: blockhash, feePayer: sessionKeypair.publicKey }).add(ix);
  tx.sign(sessionKeypair);

  const signature = await erConn.sendRawTransaction(tx.serialize(), { skipPreflight: false });
  return { signature };
}

/**
 * Opens an ER WebSocket subscription to `MatchAccount` so the client receives
 * opponent shot updates in real time.
 */
export function subscribeMatchEr(
  erFqdn: string,
  matchPdaStr: string,
  onAccountBase64: (b64: string) => void
): void {
  if (erWs) {
    erWs.close();
    erWs = null;
  }
  const wsUrl = erFqdn.startsWith("ws")
    ? erFqdn
    : `wss://${erFqdn.replace(/^https?:\/\//, "")}`;
  erWs = new WebSocket(wsUrl);
  erWs.onopen = () => {
    erWs?.send(
      JSON.stringify({
        jsonrpc: "2.0",
        id: 1,
        method: "accountSubscribe",
        params: [matchPdaStr, { encoding: "base64", commitment: "confirmed" }],
      })
    );
  };
  erWs.onmessage = (ev) => {
    try {
      const msg = JSON.parse(ev.data);
      const b64 = msg?.params?.result?.value?.data?.[0];
      if (typeof b64 === "string") {
        onAccountBase64(b64);
      }
    } catch {
      // Ignore malformed notification frames
    }
  };
}
