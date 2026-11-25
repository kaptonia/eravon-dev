# eravon CLI · output schema and exit codes

This document is the readable form of the output shapes, exit codes, refusal reasons and flags of the
`eravon` command line. Programs that call it and the command line itself follow the same contract.

The source of truth in the code is `crates/eravon-cli/src/codes.rs`. Three of its closed tables are
written out here in checkable form: exit codes, refusal reasons and output keys, matching `Exit::ALL`,
`Reason::ALL` and `Key::ALL` entry by entry. The verbs and each verb's flags come from `ACCEPTS`, and the flag
names from `ALL_FLAGS` and `MORE_FLAGS`, in `verbs.rs` (section 8); `eravon contract` answers all of it as one
value (section 10).

---

## 1 · General rules

1. **stdout is one canonical JSON value, with no trailing newline.** Members are in byte order, no
   whitespace, integers written plainly; the bytes are produced by `json::canon_bytes` in `eravon`; the
   command line has no printer of its own.
2. **One value per invocation.** A line end is not a separator.
3. **Misuse writes zero bytes to stdout.** "Are there any bytes?" is a one-bit signal for the caller:
   bytes mean an answer, no bytes mean misuse, and the two can be told apart without parsing. There is only
   one place that prints (`out::emit`), and it never returns; the misuse exit (`out::misuse`) writes only to
   stderr.
4. **A lower layer's name is passed through as it is.** A refusal that a lower layer gave is answered
   `E_V_DOWN`, with that layer in `layer` and its own name in `downToken`; the command line never folds or
   renames it.
5. **`--now` injection.** Every seller and buyer verb takes the current time from `--now` (seconds);
   deadlines and windows are judged by it and by chain time.
6. **Secrets come from files as well.** Each secret flag (`--passcode`, `--new-passcode`, `--file-passcode`,
   `--again`, `--phrase`, `--key`) has a file form, `--<flag>-file <path>` (`args::STANDS_FOR`): the file must be
   readable by its owner only, hold at most 4096 bytes of UTF-8 text, and loses one trailing line end. A verb
   whose list takes the flag takes its file form; giving both is misuse. The private key is judged by the family's
   one reading instead (`Args::key`, before the verb runs): white space and line ends at either end of `--key-file`
   are dropped, and a key that is not sixty-four hex digits, zero or past the curve's order, or a key file other
   accounts can read, is misuse (`E_KEY`) naming the flag it came by, or the path by its place and length.
7. **Endpoint addresses are never repeated.** An endpoint address that does not read is refused naming which
   endpoint of the table and its length, never the address (it may carry an API key); one that reads is said in
   every answer by its scheme, host and port only, never its path or query.
8. **One value per flag.** A flag given twice is misuse unless it is repeatable (section 8).
9. **One exception: `mcp`.** Rules 1 and 2, and rule 3's one place that prints, hold for every verb but `mcp`.
   `eravon mcp` speaks the Model Context Protocol on stdin and stdout: for as long as its input stays open it writes
   one message per line, each line one canonical JSON value followed by a line end. Its one writer is `out::frame`,
   which returns so the next message can follow; every other verb still prints once through `out::emit`, which never
   returns. `mcp` takes one flag, `--rest-keys` (section 13); any other is misuse and writes zero bytes, as rule 3 says.
   Section 13 is the protocol.

## 2 · Exit codes

| Code | Name | Meaning | stdout |
|---|---|---|---|
| 0 | Affirmed | Answered, and the answer is affirmative (`ok: true`); a fact that is "no" (`matches: false`, `found: false`) is still an answer | one canonical JSON value |
| 1 | Denied | Answered, and the answer is negative: the bytes, the law or the local state said no | one canonical JSON value |
| 2 | Misuse | Misuse: malformed arguments, an unreadable path, a flag the verb does not know | **zero bytes** |
| 3 | Partial | Answered, but neither affirmative nor negative: the action went part way and whether it took is unknown | one canonical JSON value |
| 4 | Unanswered | **Could not answer**: out of reach, disagreeing, unreadable, locked by another | one canonical JSON value |

A refusal exits by the class of the name that says why: the lower layer's name in `downToken` when the refusal
passes one through, its own `reason` otherwise; a refusal that carries `txs` already sent exits 3 unless its name
exits 4. Two closed sets name the classes (`eravon_literals::schema::PARTIAL` and `UNANSWERED`); **every other
refusal name exits 1**. A refusal through the desktop's door exits as its name exits here (section 11).

- Exit 3: `E_V_UNCONFIRMED`; through the desktop's door, `E_QUEUED`.
- Exit 4: `E_CHAIN_TRANSPORT`, `E_CHAIN_ENDPOINT`, `E_CHAIN_DISAGREE`, `E_CHAIN_WRONG`, `E_CHAIN_ECHO`, `E_CHAIN_UNREAD`, `E_STORE_IO`, `E_STORE_LOCKED`, `E_STORE_MACHINE`, `E_VAULT_IO`, `E_V_IO`, `E_APP_IO`, `E_ZK_IO`, `E_QUOTE_FEED`, `E_UNREACHABLE`, `E_TX_NOT_YET`; through the desktop's door, `E_DESKTOP`, `E_OUTCOME_LOST` and each network refusal by its command-line name: `E_NO_ENDPOINT`, `E_DISAGREE`, `E_SCAN_REFUSED`, `E_CHAIN_SHAPE`, `E_NODE_TLS`, `E_PROXY_UNREACHABLE`, `E_PROXY_CREDENTIALS_MISSING`, `E_PROXY_CREDENTIALS_REFUSED`, `E_NODE_TIMEOUT`, `E_ANSWER_TOO_LONG`, `E_ANSWER_NOT_JSON`, `E_RATE_LIMITED`, `E_METHOD_MISSING`, `E_NODE_AUTH`, `E_SERVICE_UNSERVED`, `E_SERVICE_KEY_MISSING`, `E_WRONG_CHAIN`, `E_NODE_REFUSED`.

The whole weight of this table is that 3 and 4 stand on their own: folding "unknown" into 0 would let a caller
take a transaction whose fate is unknown as done; folding "no answer" into 1 would read a node out of reach as
"no".

## 3 · Misuse

Exit 2, zero bytes on stdout. **The first line of stderr** has the form `<REASON> <subject>`, where the subject
runs to the end of the line. `REASON` is `E_ARGS` (a missing, repeated, unknown or malformed flag, a verb outside
the table, two forms of one value given together), `E_UNREADABLE` (a file the person named cannot be read or does
not read as what it should be) or `E_KEY` (a private key that is not one). The subject is the thing at fault and
nothing else, and it never carries a word the person typed: only names from the command line's own tables are said
as they are, a flag of the flag table (section 8) as `--name`. Every other word (a value, a path, a flag not in the
table, a word standing where a flag belongs, a verb not in the table) is named by its place among the arguments
(the verb is `#1`) and its length, as `#3 (12 bytes)`; a word read from a file the person named, by its length
alone, as `(12 bytes)`. A secret given in any spelling therefore never lands in a terminal or a log. The second
line says it for people in the system's language: Chinese when the first of `LC_ALL`, `LC_MESSAGES`, `LANG`,
`LANGUAGE` that is set starts with `zh`, English otherwise. The lines after the first are not part of the
contract; the first line, stdout and the exit code are the same in either language.

`eravon seller-terms-hash --data d --now 1 --file ""`:

```
E_ARGS --file
a path may not be empty
```

## 4 · Refusal reasons

Names from the lower layers are passed on unchanged in `downToken`, never renamed; this table covers the names the
command line answers by itself (`reason`). The family's own rows (`E_ARGS` to `E_REKEYING`) are the family
command line's table as it stands; this command line's verbs answer by the rows after them.

One app version pins one contract for new work (`eravon.standard/1` §13: old instances run out under the old code). A
case made under an earlier generation of the standard is written by one switch, the whole machine's (the settings page's
**Show past contracts**, and either seat's `settings-past-cases --on true|false`, through the desktop too; off by default). With it off, the case is not listed and every verb that would write to it (sign, send, hand out a confirmation,
cancel) is refused before anything is signed, built, sent or kept, as `E_V_DOWN` with `downToken` `E_A1_PAST_CONTRACT`
(`detail` ends in 往代合约上的案:在设置里打开往代案(命令行 settings-past-cases --on true)后操作, exit 1). With it on, those verbs write it in its generation's form.
Whatever the switch, a listing that names an earlier generation's logic opens no new case: the verbs that say so refuse
first, as `E_V_DOWN` with `downToken` `E_A1_PAST_LISTING` (`detail` ends in 往代合约的清单不能再开新案, exit 1). New listings,
payments and cases are made under the pinned contract only.

| token | Meaning | Usual code |
|---|---|---|
| `E_ARGS` | Malformed arguments | 2 |
| `E_UNREADABLE` | A file could not be read, or the ledger is ERAVON Desk's sealed local data (section 3) | 2 |
| `E_KEY` | The private key is not a scalar in [1, n−1] | 2 |
| `E_RANDOM` | The machine could not provide randomness | 4 |
| `E_LEDGER` | The storage layer (`eravon-store`) refused (with its code and details) | 1 |
| `E_ENTRY` | The core (`eravon`) refused this entry (with its token) | 1 |
| `E_TIP_ABSENT` | This lineage has no entries at all | 1 |
| `E_ENTRY_ABSENT` | A named entry was not found in the store (not the same as "the lineage is empty") | 1 |
| `E_TIP_FORKED` | More than one entry at the highest seq: the ledger has forked, and the command line does not pick one; on the `init` side, more than one distinct identity at seq 0 (several roots already exist); on any writing verb, a ledger that holds two roots (or would, with this entry) and no `--root` naming the one to write under, `--seq` / `--prev` given by hand included | 1 |
| `E_SCAN` | The anchoring layer (`eravon-anchor`) refused to answer the scan (with its code) | 4 |
| `E_ENDPOINTS_DISAGREE` | Several endpoints returned readings that disagree | 4 |
| `E_UNREACHABLE` | The endpoint was unreachable, the send failed, or the wait timed out; for `anchor`, also every failure before the broadcast that is not a refused estimate (section 6); for every verb that sends, a broadcast no endpoint took after the transaction was signed and its hash recorded: it is out, not refused (with `tx`; the same command run again asks about it by that hash before anything new is signed, and an answer about that hash that does not read is this same code with that `tx`). When the endpoint went unreached because its proxy asked who is calling, `detail` carries how: `PROXY_CREDENTIALS_MISSING` (no credentials were given with it) or `PROXY_CREDENTIALS_REFUSED` (the ones given were refused), and the line on stderr says how `--proxy` carries them (that line also comes with every other exit-4 answer for the same cause, such as `E_V_DOWN`). When the connection followed the system, went without its automatic configuration script and was not made, the line on stderr says the script's trouble and the way out instead: remote http, `Proxy script is on remote http, not used: give a proxy with --proxy`; not fetched, `Can't fetch the proxy script: start your proxy app, or give a proxy with --proxy`; any other, `Proxy script failed (<code>): give a proxy with --proxy` with its `PAC_*` code (in Chinese per section 3); stdout is the same with or without it | 4 |
| `E_TX_STATUS` | The transaction was included in a block but its status is not 1 | 1 |
| `E_TX_NOT_YET` | The wait ran out and the transaction is not in a block yet; for every verb that sends one transaction, with `tx` and `count` (the seconds waited): it is out, its fate unknown, never an affirmative answer (the same command run again asks about it by that hash before anything new is signed) | 4 |
| `E_TX_VOID` | What was sent will never be included: no node holds it and its nonce was used by another transaction; nothing new was sent by this answer (`tx` names it) | 1 |
| `E_KIT` | The kit layer judged this kit invalid (with the kit law verdict) | 1 |
| `E_BADGE` | The kit layer refused to encode or decode the badge | 1 |
| `E_FRAGMENT` | The fragment lacks one of anchors / basis and cannot be assembled into an audit input | 1 |
| `E_ALREADY_ROOTED` | `init`: this ledger already has a root (the core recognises exactly one seq 0) | 1 |
| `E_NOT_EMPTY` | `init`: the ledger is not empty, and the core cannot recognise a root in it (unreadable stray files, bytes whose name fits an entry but that the core refuses, entries with no root) | 1 |
| `E_RETRACTION` | `retract`: the production rules of the deletion convention refused this entry, with the convention's `token` (`E_RETRACT_SHAPE` subject missing or not hex32, `E_RETRACT_NOT_IN_LEDGER` not on this ledger's lineage, `E_RETRACT_NOT_A_WORK` not a `history`, `E_RETRACT_REPEATED` already retracted); the ledger is left untouched | 1 |
| `E_WOULD_BREAK` | Every entry-writing verb (`init` and `retract` included): the core's offline audit of this ledger with the entry about to be written finds a chain finding of law §8.3 the ledger did not already have (a key that no longer holds the seat, a sequence gap, a broken link, an equivocation), whether hard or not; `entryId` is the entry that would have been written and `names` the findings' names; not one byte is written | 1 |
| `E_GRANT_FILE` | `check-grant`: `--grant` is a grant file (the app's single-file bundle) that does not open by the reading the app uses, with the refusing layer's `token` (the bundle shape's code, the kit law verdict, `E_GRANT_FILE_CODE` no grant code in it, a badge token, or `E_GRANT_FILE_CHAIN` with `entryId` for a hop the code names that the bundle does not carry) and `detail?`; nothing is checked | 1 |
| `E_GAS_REFUSED` | `anchor`: the endpoint refused the gas estimate for a reason about the call itself (by one table, `said::refuses_the_call`: a member about the call, or the node's JSON-RPC error with a numeric `code` the table does not name; taken as "the call would revert", the node's words in `detail`), or estimated it above the ceiling of 200,000 (it would run out of gas with the fee paid); a refusal for the endpoint's own reasons (a rate limit, a missing method, credentials, a wrong chain, an error without a numeric `code`, a page at an HTTP status) says nothing about the call and is `E_UNREACHABLE` (exit 4) instead; nothing is broadcast either way | 1 |
| `E_DESKTOP` | `--desktop` (section 11): the desktop gave no answer for that data root; `detail` says why, one of `NOT_OPEN` (no door for that data root: the desktop is locked, does not have that data root as its writer, has "Through the desktop app" switched off, or is not running; a data root another machine writes is answered by the store's name instead, section 11), `CLOSED` (it locked, let the data root go or quit before it answered), `PATH_TOO_LONG` (the door's place is longer than this system's local channel takes), `NOT_YOU` (the door is kept by another user), `BROKEN` (it broke off, or answered in a form this version does not read), `NO_MACHINE` (this user's machine folder cannot be found), `ALONE` (no door because "With a credential" is on, section 12: the desktop keeps its door shut while that switch is on; write without `--desktop`) | 4 |
| `E_ON_DESKTOP` | `--desktop`: the action asks for the passcode, so it is done on the desktop and never through its door; nothing was done | 1 |
| `E_DOOR_UNREAD` | `--desktop`: the desktop could not read the request it was handed (not this version's form, too large, a verb its door does not take); `token` its code, `detail` its evidence. The door's own name: no verb run directly meets it | 1 |
| `E_IN_FLIGHT` | `--desktop`: the desktop is already doing what was asked (an estimate or a send still running); nothing new was started; `token` its code, `detail` its evidence | 1 |
| `E_OUTCOME_LOST` | `--desktop`: the desktop began what was asked and its outcome was lost before it answered (its worker stopped); whether it was done is not told; `token` its code, `detail` its evidence | 4 |
| `E_REKEYING` | `--desktop`: the desktop is changing its vault's key (a rekeying or a swap under way); nothing is written or sent until it ends; `token` its code, `detail` its evidence | 1 |
| `E_GOODS_QR_OVER` | `seller-product-qr`: the product's payment link is past the QR byte budget; nothing written | 1 |
| `E_GOODS_QR_SELFCHECK` | `seller-product-qr`: the code drawn does not read back to the link; nothing written | 1 |
| `E_V_ARG` | A flag value is malformed in a way only the verb can judge (the shape of the call is fine) | 1 |
| `E_V_DOWN` | A lower layer refused: `layer` names it, `downToken` is its own name (which decides the exit), `detail` its words; a passcode rule names the rule in `rule` | by `downToken` |
| `E_V_EXISTS` | What the verb would create already exists | 1 |
| `E_V_FORM` | `seller-zikaron-status`, `seller-zikaron-kits`: what was found is not in the form read | 1 |
| `E_V_IO` | The disk could not be read or written (the interface, the path and the system's words in `detail`) | 4 |
| `E_V_MISSING` | The record named does not exist | 1 |
| `E_V_NOT_YET` | This door is not available here: `door` names it and `owner` who provides it | 1 |
| `E_V_PRECHECK` | A local precheck stopped the call before anything was signed: `gate` names it | 1 |
| `E_V_REVERTED` | The transaction was sent and the chain reverted it (`txHash`) | 1 |
| `E_V_SENT_VOID` | A send made before from this machine can never be included (`txHash`, `nonce`); nothing is sent, and the record marks it void | 1 |
| `E_V_STATE` | The local state does not allow this step (no active key, the seat not ready, the vault locked) | 1 |
| `E_V_UNCONFIRMED` | The transaction was sent and whether the chain took it cannot be told yet; it must not be sent again before it is checked (`txs` for a series) | 3 |

## 5 · The two families of answers

**Answers**: one object starting with `{"ok":…}`. For an affirmative answer `ok` is true and the verb's members
follow (section 6). For the negative, partial and unanswered cases `ok` is false and `reason` is present, with
`detail` (a sentence for people, never branched on) and the context members the refusal carries: `layer`,
`downToken`, `rule`, `gate`, `txHash`, `txs`, `nonce`, `door`, `owner`, `count`, `desktop`. `ok` answers "is this
an affirmative answer"; the three other states are told apart by the exit code.

**Answers through the desktop**: when the desktop holding the data root runs the verb (section 11), its answer is
the verb's own answer, the same object, and the command line exits by it.

## 6 · Per verb

> Notation: `?` marks a member that is present only under some conditions. Every answer also has `ok` (true for
> an affirmative answer), and negative ones also have `reason`. Every seller and buyer verb can refuse with
> `E_V_IO`, `E_V_MISSING`, `E_V_EXISTS`, `E_V_STATE`, `E_V_ARG`, `E_V_DOWN` and `E_V_NOT_YET`; the rows add the
> verb's own. A verb the desktop's door takes can also answer `E_DESKTOP` and the names of section 11's table of the desktop's refusals; one that needs a
> secret, `E_ON_DESKTOP` (section 11). **Send members** of a verb that builds a transaction: `tx`, `sent`,
> `why`, and when sent `txHash`, `endpoint`, `nonce`, `gasLimit`, `feeSource`, `receipt`; with `endpointCount` and
> `endpointSource`. An affirmative answer's `receipt` is the block's (`status` 1) or, with `--wait 0`, `waited:false`; a wait that
> ran out is `E_TX_NOT_YET`, a receipt no node would give `E_UNREACHABLE` (both with `tx`), a revert `E_V_REVERTED`. **Company members** of a verb that can export a company proposal (`--export-proposal`):
> `company`, `face`, `proposal`, `time`.

| Verb | Code | Family | stdout members |
|---|---|---|---|
| `contract` | 0 | shell | `exits`, `reasons`, `standsFor`, `verbs` (section 10) |
| `mcp` | 0 | protocol | no one value: one message per line while its input is open (section 13); exit 0 once it closes |
| `seller-vault-init` | 0 | shell | `address`, `identities`, `kdfLogN`, `kdfMs`, `seat`, `trouble`? |
| `seller-vault-import` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `identities`, `kind`, `trouble`? |
| `seller-vault-derive` | 0 | shell | `address`, `path`, `role` |
| `seller-vault-lock` | 0 | shell | `door`, `open`, `wrongCount` |
| `seller-vault-unlock` | 0 | shell | `door`, `open`, `opened`, `wrongCount` |
| `seller-vault-passcode` | 0 | shell | `changed`, `wrongCount` |
| `seller-vault-recover` | 0 | shell | `recovered`, `wrongCount` |
| `seller-vault-list` | 0 | shell | `count`, `identities`, `locked`, `wrongCount` |
| `seller-vault-accounts` | 0 | shell | `accounts`, `current`, `seat` |
| `seller-vault-backup` | 0 | shell | `address`, `bytes`, `file`, `landed` |
| `seller-vault-import-words` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `kind`, `label` |
| `seller-vault-new-key` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `label`, `phrase`, `seat` |
| `seller-vault-phrase` | 0 | shell | `address`, `phrase`, `words` |
| `seller-vault-rebuild` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `otherKeysCounted`, `otherKeysLost`, `primary` |
| `seller-vault-remove` | 0 | shell | `current`, `homeKept`, `removed` |
| `seller-vault-reset` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `identities`, `phrase` |
| `seller-vault-restore` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `kind`, `label` |
| `seller-vault-switch` | 0 | shell | `current`, `home`, `seat` |
| `seller-vault-rotate` | 0 | shell | `backupAgain` (after a run: the identity's backup no longer holds its key in office), `cases`, `casesUnread` (`chainId`, `name`, `seat`, `why`: a chain whose cases in flight did not read whole), `chains`, `continue`, `deposits`, `fund`, `funds`, `handed` (`chainId`, `id`, `instance`, `seat`), `historyLinked`, `left`, `leftOn` (after a run with `--leave-coins true`: the tokens left on the former key), `letExpire`, `new`, `offers` (`chainId`, `digest`, `id`, `seat`), `old`, `orders` (`chainId`, `digest`, `id`, `seat`), `refunds` (`id`, `seat`: paid orders not opened whose deposit was signed on the old key; they refund at their deadline), `owed` (`chainId`, `how` `register` or `revoke`, `id`, `kind` `order`, `offer` or `terms`: what the rotation decided and has not landed on this seat), `owedOther` (how many the identity's other seat owes so), `phrase`, `refused` (the listing: `name`, `seat`, `why` where the identity's other seat's own list is refused; the run stops on that seat the same way), `sent`, `state`, `swept` (`chainId`, `from`, `state` `moved` with `amount` and `tx`, or `short` with `balance` and `fee`), `stranded` (the listing: `chainId`, `key` and `seat` where a former key this vault no longer holds left its balance unmoved; said, nothing sent), `terms` (`chainId`, `id`, `seat`, `termsHash`), `txs`, `txsAtMost` (the listing, every seat handed on together: `txs` the transactions sure to be sent, `txsAtMost` with the fee top-ups, the funding binding and the balance moves the chain may then call for), `unfinished` (whether a change is left part way, as `--continue` left out reads it), `unswept` (the chains whose old balance is still to go, in the listing and after a run) |
| `seller-payout-set` | 0 | shell | `key`, `payout`, `resignsPending` |
| `seller-payout-show` | 0 | shell | `key`, `payout` |
| `seller-home-stand` | 0 | shell | `data`, `heldBy`, `heldPid`, `markUnread`, `mirrorCutAt`, `mirrorFrom`, `otherMachine`, `stale`, `staleSays`, `writable` |
| `seller-terms-build` | 0 | shell | `amount`, `bytes`, `candidates`, `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `feesWhy`? (`detail`, `name`), `id`, `termsHash` |
| `seller-terms-hash` | 0 | shell | `termsHash` |
| `seller-history` | 0 | shell | `chainId`, `history` (`attempts`, `cases`, `consents`, `documents`, `keys`: `eravon.link/1` §6.5, as `erl history` writes them), `who` |
| `seller-terms-check` | 0 | shell | `amount`, `chainId`, `expiry`, `guilds`, `judges`, `ladder`, `nonce`, `sellerKey`, `termsHash` |
| `seller-offer-sign` | 0 | shell | `count`, `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `feesWhy`? (`detail`, `name`), `id`, `signatures`, company members |
| `seller-link-encode` | 0 | shell | `bytes`, `link` |
| `seller-link-decode` | 0 | shell | `chainId`, `hash`, `tx` |
| `seller-receipt-paste` | 0 | shell | `budget`, `buyerKey`, `candidate`, `caseId`, `id`, `instance`, `openBy`, `verdict` |
| `seller-watch` | 0 | shell | `agreement`, `balance`, `caseId`, `funded`, `instance`, `need`, `priceAge`, `priceAnswer`, `priceDecimals`, `priceUpdatedAt`, `priceFeed`, `priceFeedDoor`, `priceFeedOwner`, `deployTx`, `expireTx`, `gap`, `gapNote`, `id`, `note`, `notice`, `say`, `state`, `verdict`, `sent`, `txs`, `enrolled`, `foreign`, `marked`, `failed`, `ticked`, `sends`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-deploy` | 0 | shell | as `seller-watch` for one order (`--id`): `agreement`, `balance`, `caseId`, `funded`, `instance`, `need`, `deployTx`, `expireTx`, `gap`, `gapNote`, `id`, `note`, `notice`, `say`, `state`, `verdict`, `sent`, `txs`, send members; company members with `--export-proposal` |
| | 1 / 3 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `seller-expire` | 0 | shell | `caseId`, `expiry`, `instance`, `openBy`, `initTx`, `txs`, send members |
| | 1 / 3 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `seller-claim` | 0 | shell | `action`, `handOver`? (`claimBlock`, `finalized`, `ready`; unread: `detail`, `name`), `instance`, `kitFiles`, `kitId`, `kitLink`, `manifest`, send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-refund` | 0 | shell | `action`, `instance`, send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-settle-offer` | 0 | shell | `bytes`, `digest`, `sig`, `post` (`caseId`, `link`, send members; company: `caseId`, `inProposal`), company members |
| `seller-settle` | 0 | shell | `action`, `instance`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-confirm-bysig` | 0 | shell | `action`, `instance`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-commit` | 0 | shell | `action`, `instance`, send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-sweep` | 0 | shell | `action`, `instance`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-dossier-export` | 0 | shell | `compliance`? (the page's path, or `detail`, `name`), `counts`?, `files`, `instance`, `report`? (the comparison's items, or `detail`, `name`), `selfcheck`?, `shape`? (`attachments`, `compliance`, `entry`, `kinds` (`count`, `kind`), `posted` (`hash`, `tx`), `rows`, `terminal`), `statement`?, `tab` |
| `seller-statement-export` | 0 | shell | `compliance`? (as `seller-dossier-export`), `files`, `instance`, `statement`, `tab` |
| | 1 | shell | `reason=E_V_NOT_YET` |
| `seller-advance` | 0 | shell | `action`, `instance`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-redraw` | 0 | shell | `action`, `instance`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-zikaron-status` | 0 | shell | `absent`, `at`, `connected`, `count`, `layer` (switched off: `absent` `E_S9_ZK_OFF`, `connected`) |
| | 1 | shell | `reason=E_V_FORM` |
| `seller-zikaron-kits` | 0 | shell | `absent`, `at`, `connected`, `kits`, `layer` (switched off: `absent` `E_S9_ZK_OFF`, `connected`, `kits` empty) |
| | 1 | shell | `reason=E_V_FORM` |
| `seller-product-new` | 0 | shell | `companyRefused`, `companyRefusedDetail`, `createdAt`, `draft`, `excluded` (`address`, `detail`, `name`: each candidate the read kept out of the terms, and why), `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `id`, `link`, `linkState`, `linkStateDetail`, `missing`, `pending`, `series` (`id`, `stage`, `stages`; empty for one stage), `termsHash`, `updatedAt`, `version` |
| `seller-product-edit` | 0 | shell | `companyRefused`, `companyRefusedDetail`, `createdAt`, `draft`, `excluded` (`address`, `detail`, `name`: each candidate the read kept out of the terms, and why), `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `id`, `link`, `linkState`, `linkStateDetail`, `missing`, `pending`, `series` (`id`, `stage`, `stages`; empty for one stage), `termsHash`, `updatedAt`, `version` |
| `seller-product-save` | 0 | shell | `companyRefused`, `companyRefusedDetail`, `createdAt`, `draft`, `excluded` (`address`, `detail`, `name`: each candidate the read kept out of the terms, and why), `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `id`, `link`, `linkState`, `linkStateDetail`, `missing`, `pending`, `series` (`id`, `stage`, `stages`; empty for one stage), `termsHash`, `updatedAt`, `version` |
| `seller-product-publish` | 0 | shell | `companyRefused`, `companyRefusedDetail`, `createdAt`, `draft`, `excluded` (`address`, `detail`, `name`: each candidate the read kept out of the terms, and why), `fees` (`amount`, `candidate`, `deposit`, `lf`, `premium`, `pricedAtOpen`, `rateAt`?, `token`, `why`?), `id`, `link`, `linkState`, `linkStateDetail`, `missing`, `pending`, `postedHash`, `postedTx`, `sent`, `why`, `txs`, `termsHash`, `updatedAt`, `version` |
| | 1 | shell | `reason=E_V_DOWN` (`E_GOODS_FEES_UNSEEN`: the fees this publish would sign are not the `fees` the product's last save answered; nothing written or signed) |
| `seller-product-list` | 0 | shell | `count`, `products` |
| `seller-product-show` | 0 | shell | `product` |
| `seller-product-live` | 0 | shell | `cands`, `deliveryNote`, `deliveryPrivate`, `description`, `draft`, `goodsPrivate`, `id`, `ladder`, `name`, `price`, `t1`, `t1h`, `t1m`, `t2`, `t2h`, `t2m`, `token` |
| `seller-product-link` | 0 | shell | `bytes`, `id`, `termsHash` |
| `seller-product-qr` | 0 | shell | `budget`, `bytes`, `id`, `out`, `px`, `version` |
| | 1 | shell | `reason=E_GOODS_QR_OVER`, `reason=E_GOODS_QR_SELFCHECK` |
| `seller-product-resign` | 0 | shell | `offers`, `terms` |
| `seller-candidate-add` | 0 | shell | `candidate`, `count`, `kind` |
| `seller-candidate-list` | 0 | shell | `count`, `candidates`, `rows` (the judges and guilds page's rows, as `CLI-SCHEMA-PEERS.md` gives them: `addedAt`, `address`, `kind`, `label`, `pill`, `seen`, `state` or `absent`, `warn`?, `flaw`?; the table not read: `detail`, `name`, `tone`) |
| `seller-candidate-show` | 0 | shell | `addedAt`, `address`, `detail` (the page's detail of the entry: `address`, `label`, `judge`, `guild` or `absent`, `warn`?, `codes`; not read: `detail`, `name`, `tone`), `kind`, `label` |
| `seller-complaint-open` | 0 | shell | `complaint` (the order page's complaint sheet, as `CLI-SCHEMA-PEERS.md` gives it: `caseId`, `guilds` (each `address`, `card`, `pointer`; not read: `refused`), `instance`, `judge`, `said`) |
| `seller-complaint-write` | 0 | shell | `complaint` (as `seller-complaint-open`, with `written`), `file` |
| `seller-candidate-remove` | 0 | shell | `count`, `removed` |
| `seller-order-list` | 0 | shell | `agreement`, `count`, `foreign`, `rows` |
| `seller-order-show` | 0 | shell | `agreement`, `detail` (the order card's five tabs as the order page answers them: `overview` (`row`, `judge`, `judgeState`, `placed`, `terms`, `termsGot`?, `termsWant`?), `delivery` (`at`, `deadline`, `done`, `files`, `note`, `tx`), `handOver`?, `dispute`? (`at`, `deadline`, `evidence`, `lf`, `lfWord`), `record`, `recordNote`, `fee` (`amount`, `amountWord`, `deposit`, `judgeFee`, `judgeFeeWord`, `lf`, `lfHeld`, `split`?)), `fee`, `handOver`? (`claimBlock`, `finalized`, `ready`; unread: `detail`, `name`), `history`, `instance`, `moments`, `order`, `status` (`claimedAt`, `deposit`, `disputedAt`, `drawBlock`, `lfHeld`, `panelHash`, `panelIndex`, `panelSize`, `pendingRedraw`, `phase`, `premium`, `redrawDeadline`, `root`, `router`, `seats`, `unpaid`), `terms`, `said`? (`detail`, `name`, `tone`) |
| `seller-vault-rename` | 0 | shell | `address`, `label` |
| `seller-seat-set` | 0 | shell | `address`, `endpointCount`, `seat` |
| `seller-backup-export` | 0 | shell | `count`, `file` |
| `seller-backup-restore` | 0 | shell | `count`, `file` |
| `seller-settings-endpoints` | 0 | shell | `address`, `endpointCount` |
| `seller-settings-network` | 0 | shell | `address`, `chainId`, `endpointCount` |
| `seller-settings-zikaron` | 0 | shell | `address`, `dir` |
| `seller-settings-zikaron-link` | 0 | shell | `address`, `on` |
| `seller-settings-zone` | 0 | shell | `address`, `zone` |
| `seller-settings-cli-path` | 0 | shell | `on`, `state` |
| `seller-settings-proxy` | 0 | shell | `way` |
| `seller-settings-token-add` | 0 | shell | `decimals`, `decimalsSource`, `label`, `token` |
| `seller-settings-token-remove` | 0 | shell | `label`, `token` |
| `seller-settings-token-decimals` | 0 | shell | `decimals`, `token` |
| `seller-settings-company` | 0 | shell | `address`, `agreement`?, `calendarBound`?, `company`?, `on` |
| `seller-settings-time-check` | 0 | shell | `address`, `on` |
| `seller-settings-past-cases` | 0 | shell | `on` |
| `seller-note-handle` | 0 | shell | `address`, `reminder` |
| `seller-export` | 0 | shell | `compliance`?, `counts`?, `files`, `instance`, `report`?, `selfcheck`?, `shape`?, `statement`? (as `seller-dossier-export`), `tab` |
| `seller-seal` | 0 | shell | `dir`, `files`, `instance`, `judge` (`address`, `name`, `pick`: `state`, with `recipient` and `seq` for `one`, `count` and `reason` for `candidates`), `manifest` |
| `seller-direct-check` | 0 | shell | `block`?, `state`, `tx` |
| `seller-direct-give-up` | 0 | shell | `state`, `tx` |
| `seller-payways-set` | 0 | shell | `address`, `saved` |
| `seller-fund-check` | 0 | shell | `agreement`, `allowance`, `available`, `balance`, `bound`, `fund`, `logic`, `token`, `deposit?`, `orders?`, `act?`, `hints` |
| `seller-fund-setup` | 0 | shell | `agreement`, `allowance`, `available`, `balance`, `bound`, `fund`, `calls`, `sent`, `why`, `txs` |
| | 0 | shell | with `--export-proposal`: `agreement`, `allowance`, `available`, `balance`, `bound`, `fund`, `allow` (company members), `fund` (company members, where not yet bound) |
| | 1 | shell | `reason=E_V_DOWN` (`E_GOODS_FUND_SELLER`: the vault is another of the seller's keys) |
| `seller-candidate-rename` | 0 | shell | `candidate`, `label` |
| `seller-product-listed` | 0 | shell | `id`, `listed` |
| `seller-product-post` | 0 | shell | `expiry`, `id`, `link`, `postedHash`, `postedTx`, `sent`, `why`, `txs` |
| | 1 | shell | `reason=E_V_DOWN` (`E_GOODS_FEES_UNSEEN`: the fees signed into the version are not the fees the seller was shown, or either was never recorded; the refusal says both, nothing posted) |
| | 1 / 3 | shell | `reason=E_V_DOWN` (`E_GOODS_POST_UNSEEN`: the post is not on the board as the listing), `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| | 1 | shell | `reason=E_V_DOWN` (`E_GOODS_KEY_HANDED_ON`: the version names a key this seat's record handed on by rotation, or the book reads this key as handed on; nothing posted) |
| `seller-product-revoke` | 0 | shell | `id`, `revoked`, `sent`, `why`, `txs` |
| | 1 / 3 | shell | `reason=E_V_DOWN` (`E_GOODS_REVOKE_UNSEEN`: the chain does not read the document as revoked), `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `seller-product-delete` | 0 | shell | `removed` |
| `seller-product-export-proposal` | 0 | shell | `file`, `id`, `timeShort`? |
| `seller-pending-bump` | 0 | shell | `instance`, `note` and the send members |
| `seller-pending-void` | 0 | shell | `instance`, `note` |
| `seller-order-label` | 0 | shell | `buyer`, `label` |
| `seller-deliver-save` | 0 | shell | `files`, `instance` |
| `buyer-vault-init` | 0 | shell | with no vault: `address`, `identities`, `kdfLogN`, `kdfMs`, `seat`, `trouble`?; with one: `address`, `endpointCount`, `seat` |
| `buyer-vault-import` | 0 | shell | as `buyer-vault-init` |
| `buyer-vault-derive` | 0 | shell | `address`, `path`, `role` |
| `buyer-vault-lock` | 0 | shell | `door`, `open`, `wrongCount` |
| `buyer-vault-unlock` | 0 | shell | `door`, `open`, `opened`, `wrongCount` |
| `buyer-vault-passcode` | 0 | shell | `changed`, `wrongCount` |
| `buyer-vault-recover` | 0 | shell | `recovered`, `wrongCount` |
| `buyer-vault-list` | 0 | shell | `count`, `identities`, `locked` |
| `buyer-vault-accounts` | 0 | shell | `accounts`, `current`, `seat` |
| `buyer-vault-backup` | 0 | shell | `address`, `bytes`, `file`, `landed` |
| `buyer-vault-import-words` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `kind`, `label` |
| `buyer-vault-new-key` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `label`, `phrase`, `seat` |
| `buyer-vault-phrase` | 0 | shell | `address`, `phrase`, `words` |
| `buyer-vault-rebuild` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `otherKeysCounted`, `otherKeysLost`, `primary` |
| `buyer-vault-remove` | 0 | shell | `current`, `homeKept`, `removed` |
| `buyer-vault-reset` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `identities`, `phrase` |
| `buyer-vault-restore` | 0 | shell | `address`, `endpoints`, `endpointsFrom`, `kind`, `label` |
| `buyer-vault-switch` | 0 | shell | `current`, `home`, `seat` |
| `buyer-vault-rotate` | 0 | shell | `backupAgain` (after a run: the identity's backup no longer holds its key in office), `cases`, `casesUnread` (`chainId`, `name`, `seat`, `why`: a chain whose cases in flight did not read whole), `chains`, `continue`, `deposits`, `fund`, `funds`, `handed` (`chainId`, `id`, `instance`, `seat`), `historyLinked`, `left`, `leftOn` (after a run with `--leave-coins true`: the tokens left on the former key), `letExpire`, `new`, `offers` (`chainId`, `digest`, `id`, `seat`), `old`, `orders` (`chainId`, `digest`, `id`, `seat`), `refunds` (`id`, `seat`: paid orders not opened whose deposit was signed on the old key; they refund at their deadline), `owed` (`chainId`, `how` `register` or `revoke`, `id`, `kind` `order`, `offer` or `terms`: what the rotation decided and has not landed on this seat), `owedOther` (how many the identity's other seat owes so), `phrase`, `refused` (the listing: `name`, `seat`, `why` where the identity's other seat's own list is refused; the run stops on that seat the same way), `sent`, `state`, `swept` (`chainId`, `from`, `state` `moved` with `amount` and `tx`, or `short` with `balance` and `fee`), `stranded` (the listing: `chainId`, `key` and `seat` where a former key this vault no longer holds left its balance unmoved; said, nothing sent), `terms` (`chainId`, `id`, `seat`, `termsHash`), `txs`, `txsAtMost` (the listing, every seat handed on together: `txs` the transactions sure to be sent, `txsAtMost` with the fee top-ups, the funding binding and the balance moves the chain may then call for), `unfinished` (whether a change is left part way, as `--continue` left out reads it), `unswept` (the chains whose old balance is still to go, in the listing and after a run) |
| `buyer-payout-set` | 0 | shell | `key`, `payout`, `resignsPending` |
| `buyer-payout-show` | 0 | shell | `key`, `payout` |
| `buyer-home-stand` | 0 | shell | `data`, `heldBy`, `heldPid`, `markUnread`, `mirrorCutAt`, `mirrorFrom`, `otherMachine`, `stale`, `staleSays`, `writable` |
| `buyer-open` | 0 | shell | `chainId`, `candidates`, `expiry`, `guilds`, `judges`, `kind`, `logic`, `amount`, `sellerKey`, `sellerPayout`, `openWindow`, `termsHash`, `token`, `stored`, `storedWhy`, `gate`, `choosable`, `acts`, `openBy`, `segments`, `standing` (`book`, `mayOpen` (`candidate`, `ok`, `why`), `place`, `revoked`; each step `ok`, else `detail`, `name`), `page` (the payment link page as `CLI-SCHEMA-PEERS.md` gives it: `checks`, `candidates` with `choosable`, `refusal`, `note`, `pricedAtOpen`, `pricedWhy`, and the rest of the page) |
| `buyer-choose` | 0 | shell | `candidate`, `offerSig`, `quote`, `sellerKey` |
| `buyer-history` | 0 | shell | `chainId`, `history` (`attempts`, `cases`, `consents`, `documents`, `keys`: `eravon.link/1` §6.5, as `erl history` writes them), `who` |
| `buyer-order-sign` | 0 | shell | `budget`, `caseId`, `depositShort`, `id`, `instance`, `openBy`, `orderDigest`, `prev`, `receiptText`, `segmentsMissing`, `sig`, company members |
| `buyer-pay` | 0 | shell | `balance`, `amount`, `to`, `token`, `amountText`, `amountDecimals`, `balanceText`, `balanceDecimals`, send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-deploy` | 0 | shell | `caseId`, `instance`, `initTx`, `txs`, send members |
| | 1 / 3 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `buyer-import` | 0 | shell | `caseId`, `id`, `instance`, `rebuilt` |
| `buyer-list` | 0 | shell | `agreement`, `cases`, `count`, `foreign`, `pending`, `rows` (the buyer orders page's table: `list`, each row as the page gives it with `acts` and `preState`; `unscanned`? where the chain scan did not complete; the table not read: `detail`, `name`, `tone`) |
| `buyer-show` | 0 | shell | `agreement`, `detail` (the order card's five tabs as the buyer orders page answers them: `overview` (`judge`, `judgeState`, `terms`), `delivery` (`done`, `files` (the item count; `null` where this seat holds no delivery record, the manifest staying with the seller), `note`), `dispute` (`deadline`, `evidence`, `lf`; empty before a dispute), `record`, `fee` (`amount`, `judgeFee`, `split`?, `mineFee`?, `mineTxs`?); `null` where `row` is), `feeQuoted`, `history`, `instance`, `row` (the order's row on the buyer orders page, as `buyer-list` gives it in `rows.list`; `null` where it is not this seat's), `status` (`claimedAt`, `deposit`, `disputedAt`, `drawBlock`, `lfHeld`, `panelHash`, `panelIndex`, `panelSize`, `pendingRedraw`, `phase`, `premium`, `redrawDeadline`, `root`, `router`, `seats`, `unpaid`) |
| `buyer-complaint-open` | 0 | shell | `complaint` (as `seller-complaint-open`) |
| `buyer-complaint-write` | 0 | shell | `complaint` (as `seller-complaint-write`), `file` |
| `buyer-confirm` | 0 | shell | `action`, `instance`, `needsSeller`, `bySig` (`data`, `digest`, `recorded`, `sig`, `to`), send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-cancel` | 0 | shell | `caseId`, `instance`, `initTx`, `txs`, send members |
| | 1 | shell | `reason=E_V_DOWN` (`E_CANCEL_OPENED`: the case is open already, the way out named) |
| `buyer-attach` | 0 | shell | `hash`, `segment`, `stored`, `pack?` |
| | 1 | shell | `reason=E_V_DOWN` (`E_SEGMENT_INLINE`, `E_SEGMENT_HASH`) |
| `buyer-offers` | 0 | shell | `caseId`, `count`, `instance`, `offers` (`buyerBps`, `document`, `expiry`, `live`, `tx`) |
| `buyer-dispute` | 0 | shell | `action`, `fee` (`lf`, `need`, `stray`), `feeTx`, `dispute`, `instance`, `needsSeller`, `bySig`, `pull`, `txs`, send members, company members |
| | 1 | shell | `reason=E_V_DOWN` (`E_P6_HANDED`: this seat handed out its confirmation on the order, so no refund request is taken; nothing sent) |
| | 1 / 3 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `buyer-settle-sign` | 0 | shell | `buyerBps`, `digest`, `expiry`, `instance`, `sigBuyer`, `sigSeller`, company members |
| `buyer-settle` | 0 | shell | `action`, `instance`, `needsSeller`, send members |
| `buyer-commit` | 0 | shell | `action`, `instance`, `needsSeller`, send members, company members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-advance` | 0 | shell | `action`, `instance`, `needsSeller`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-redraw` | 0 | shell | `action`, `instance`, `needsSeller`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-sweep` | 0 | shell | `action`, `instance`, `needsSeller`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-withdraw-to` | 0 | shell | `amount`, `balance`, `to`, `token`, `amountText`, `amountDecimals`, `balanceText`, `balanceDecimals`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-wallet-balance` | 0 | shell | `address`, `agreement`, `balance`, `formers` (`address` with `balance` or `why`: each former key of the seat whose balance of it can move to the key in office; without `--address`), `native`, `token` |
| `buyer-wallet-send` | 0 | shell | `amount`, `balance`, `to`, `token`, `amountText`, `amountDecimals`, `balanceText`, `balanceDecimals`, send members |
| | 1 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `buyer-wallet-former-move` | 0 | shell | `address`, `from`, `moves` (`amount`, `token`: what it moves; `token` empty for ETH, its amount the balance before its own fee), `sent`; with `--send true` also `moved` (`amount`, `token`, `tx`: each transfer sent, the tokens then the ETH) and `paid` (`amount`, `token`, `tx`: each fee the key in office paid in to the former key); without it `why`; `endpointCount`, `endpointSource` |
| | 1 | shell | `reason=E_V_DOWN` (`token=E_VAULT_NO_IDENTITY`: not a former key of this seat; `token=E_P7_AMOUNT`: nothing to move), `reason=E_V_REVERTED`; stopped part way, the stopping step's reason with every transaction already sent |
| `seller-wallet-send` | 0 | shell | as `buyer-wallet-send` |
| | 1 | shell | `reason=E_V_DOWN` (`token=E_P7_AGAIN`: `--to-again` is not `--to`), `reason=E_V_PRECHECK`, `reason=E_V_REVERTED` |
| `seller-wallet-former-move` | 0 | shell | as `buyer-wallet-former-move` |
| `buyer-wallet-tx` | 0 | shell | `agreement`, `blockNumber`, `from`, `hash`, `to`, `value` |
| `buyer-expire` | 0 | shell | `caseId`, `expiry`, `instance`, `openBy`, `initTx`, `txs`, send members |
| | 1 / 3 | shell | `reason=E_V_PRECHECK`, `reason=E_V_REVERTED`, `reason=E_V_UNCONFIRMED` |
| `buyer-vault-rename` | 0 | shell | `address`, `label` |
| `buyer-seat-set` | 0 | shell | `address`, `endpointCount`, `seat` |
| `buyer-backup-export` | 0 | shell | `count`, `file` |
| `buyer-backup-restore` | 0 | shell | `count`, `file` |
| `buyer-settings-endpoints` | 0 | shell | `address`, `endpointCount` |
| `buyer-settings-network` | 0 | shell | `address`, `chainId`, `endpointCount` |
| `buyer-settings-zikaron` | 0 | shell | `address`, `dir` |
| `buyer-settings-zikaron-link` | 0 | shell | `address`, `on` |
| `buyer-settings-zone` | 0 | shell | `address`, `zone` |
| `buyer-settings-cli-path` | 0 | shell | `on`, `state` |
| `buyer-settings-proxy` | 0 | shell | `way` |
| `buyer-settings-token-add` | 0 | shell | `decimals`, `decimalsSource`, `label`, `token` |
| `buyer-settings-token-remove` | 0 | shell | `label`, `token` |
| `buyer-settings-token-decimals` | 0 | shell | `decimals`, `token` |
| `buyer-settings-company` | 0 | shell | `address`, `agreement`?, `calendarBound`?, `company`?, `on` |
| `buyer-settings-time-check` | 0 | shell | `address`, `on` |
| `buyer-settings-past-cases` | 0 | shell | `on` |
| `buyer-note-handle` | 0 | shell | `address`, `reminder` |
| `buyer-export` | 0 | shell | `compliance`?, `counts`?, `files`, `instance`, `report`?, `selfcheck`?, `shape`?, `statement`? (as `seller-dossier-export`), `tab` |
| `buyer-seal` | 0 | shell | `dir`, `files`, `instance`, `judge` (`address`, `name`, `pick`: `state`, with `recipient` and `seq` for `one`, `count` and `reason` for `candidates`), `manifest` |
| `buyer-direct-check` | 0 | shell | `block`?, `state`, `tx` |
| `buyer-direct-give-up` | 0 | shell | `state`, `tx` |

### What each verb does

- `seller-vault-init`: Creates the key vault in the data root with a mnemonic primary identity whose twelve words come from `--phrase`; this verb neither generates nor shows a phrase. Reports the key-derivation parameter (`kdfLogN`: scrypt n = 2^18, r 8, p 1, the fixed shipped floor) and the milliseconds the derivation took. Where no key store is there, files sealed under one that is gone are moved aside before the new passcode seals (as the first run's passcode step does), how many and where said beside the answer (`trouble`, `LOCAL_SET_ASIDE`). The seat's home is made on the network `--chain` names (a known network's chain id), else on the head row of the known network table (mainnet); a `--chain` no known network lives on is refused as a malformed setting before anything is written.
- `seller-vault-import`: Adds a key this client makes to the vault as a new seller identity, born on its seat; a key handed in (`--key`, `--key-file`) is refused by name before anything is read (`E_VAULT_PARTY_KEY`: no seat takes a key from outside).
- `seller-vault-derive`: Answers the derived address and derivation path for a role. No private key appears in the answer.
- `seller-vault-lock`: Zeroes the master key held by this process and answers the vault door state and the wrong-passcode count. Each command is its own process, so this reports the state after locking.
- `seller-vault-unlock`: Checks the passcode, unlocks the vault and answers what was opened and the wrong-passcode count.
- `seller-vault-passcode`: Changes the vault passcode (`--new-passcode`, repeated in `--again`) after checking the current one.
- `seller-vault-recover`: Recovers the primary identity from its mnemonic (`--phrase`) and sets a new passcode.
- `seller-vault-list`: Lists the identities in the vault, whether it is locked, and the wrong-passcode count.
- `seller-vault-accounts`: Lists this seat's accounts, each identity by its key in office, and its active key. No private keys.
- `seller-vault-backup`: Writes an identity's 32-byte private key as a keystore V3 backup key file (scrypt, aes-128-ctr; for a mnemonic identity, the private key of its address) into the `--out` directory, readable by its owner only and protected by a file passcode entered twice; the file is read back before the answer, and `landed` is true only when the read-back form is compliant and states this address (else `E_VAULT_BACKUP_NOT_LANDED`).
- `seller-vault-import-words`: Imports an existing mnemonic (`--phrase`) as a secondary identity of this seat.
- `seller-vault-new-key`: Generates a new mnemonic key as a secondary identity of this seat. The twelve words appear in this answer only and are not written to disk or traces.
- `seller-vault-phrase`: Shows an identity's mnemonic after a fresh passcode check.
- `seller-vault-rebuild`: Reopens the vault with the primary identity's backup key file (`--file`, `--file-passcode`) under a new passcode, for a data root whose vault's passcode is lost; a data root with no vault is refused by name (`E_VAULT_PARTY_KEY`: a key file enters no seat, `eravon.terms/1` §5.5). Reports how many other keys became unusable and whether that count is known. As the mnemonic route, it changes the passcode alone: every seat's active key stays the one it was. The global settings are read to be changed as every settings write reads them: a file that is not there is laid down again from the birth values with this seat ready; one that does not read is left as it is and said beside the answer (`trouble`, `E_STORE_UNREAD`).
- `seller-vault-remove`: Removes a non-primary key after a passcode check (the primary is `PRIMARY_DELETE`). Its identity directory and order files stay on disk, so importing the same mnemonic again restores them.
- `seller-vault-reset`: Makes a new identity (new words, or `--phrase`) and sets it as primary under the current passcode, as the identity page's "New identity" and "Set as primary" do; the former primary stays as a secondary identity and the passcode does not change (`vault-passcode` changes it). Answers the new address, and `phrase` with the words when they were made here (empty when given).
- `seller-vault-restore`: Refuses a backup key file (`--file`, `--file-passcode`) by name whatever it holds (`E_VAULT_PARTY_KEY`: a key file enters no seat, `eravon.terms/1` §5.5); nothing is added. An identity comes back through its twelve words, a new key, or a whole-machine backup.
- `seller-vault-switch`: Switches this seat's active key to `--address`; the identity's data directory follows the address.
- `seller-vault-rotate`: Rotates this seat's key (`eravon.link/1` §10). Without `--send true` it lists what a rotation does; with it and `--continue true`, the key's record moves to a new key on the succession book of the network the seat's home is on (`declare` from the old key, `accede` from the new; a home's other networks are not walked) and the new key registers the old key's unsubmitted orders and offers; a chain that stops is a `left` row with its `chainId` and the chains after it still move, and once the new key has taken the record over on this machine the seat's key in office becomes the new key, in the identity's own row: the identity and its home stay, the accounts list as many rows as before with `current` on the new key, and, for an identity of recovery words, the new key's twelve words become the identity's words (for the primary identity, the words that recover the vault), while an identity of an adopted key changes to a new single key and is given no words (`phrase` left out; its backup no longer holds the key in office, `backupAgain` true: export its key file again or make a whole-machine backup again); both seats of a mnemonic identity change key together, each taking office once its own chains with nodes took the accession (a seat whose old key could not pay there keeps it in office, and the same run again hands it on), and the list is the lists the run hands on, seat by seat, joined: each seat's chains (`chains[].seat`), its paid orders, handed-out confirmations, offers and documents on sale (each with its `seat`) and both seats' transactions (`txs`, `txsAtMost`); the other seat with no chain to read is passed by as the run passes it by, and any other refusal of its list is listed under `refused`; a rotation that moved the record on some chains and not on others is finished by the same run again (and listed so without `--send true`), `old` then naming the former key and `new` the seat's key now; `--let-expire` and `--revoke` leave a paid order to its refund and take a product down instead of registering them, on either seat (a product taken down is recorded off sale); a funding wallet whose key is not here is listed with the `acceptFunding` call it sends; `--continue false` makes a new key only, added as an identity of its own that becomes current, as adding a key does. Left out, `--continue` is what the change stands at (`unfinished`, the identity page's judgement too): true where a change is left part way (a key made ready and not in office, new words waiting, a chain still on the former key, a balance still to move, an item decided and not landed), false otherwise. Where the new keys take office while the new words they were made from are not on this machine (its data restored from a whole-machine backup made part way), the run says so in `left` (`E_V_ROTATE_WORDS_GONE`): the identity's words and recovery seal stay the words before. `--export-proposal` with `--to` writes a company's two proposals after checking the book's state. The list names under `handed` each confirmation the old key handed out that nobody submitted: from the accession on it is consent no longer, and the order opens to the refund request again. Each chain is read by the identity's nodes there, with `--roots` and `--proxy` as every verb takes them; `--endpoint` or `--table` gives the nodes of the one chain `--chain` names in their place. Every transaction is sent with `--wait`, `--gas-limit`, `--max-fee` and `--priority-fee`. Once a chain's record has moved, what the old key holds there goes to the new key, less the transfer's fee (`swept`: `moved`, or `short` where the balance does not pay that fee, the old key then sending nothing); a chain whose balance has not yet gone is listed under `unswept` and finished by the same run again. A former key this vault no longer holds finishes nothing: its unmoved balance is listed under `stranded` and holds no later rotation back. A key whose record already moved on a chain is refused before a new key is made (`E_V_DOWN`, `downToken` `E_V_ROTATE_MOVED`). A new rotation while the seat's seller key holds any token is refused before anything is made or sent (`E_V_DOWN`, `downToken` `E_V_ROTATE_HELD`) unless `--leave-coins true` is given: the tokens then stay on the former key and the answer lists them under `leftOn` (moved back by `*-wallet-former-move`); a rotation left part way goes on. Nodes given with `--chain` naming another network than the home's are refused (`downToken` `E_V_ROTATE_OFF_NETWORK`), nothing listed or sent. Each chain is read and sent by the nodes of the seat's home, the one home before and after the key changes. On each chain where the record moved, what the rotation decides for each paid order and each offer (register, leave to its refund, take down) is kept with the new key before anything is sent there, and each item marked once it lands: while one has not landed, on this seat or on the identity's other seat, the rotation is unfinished, the same run again sends exactly those, as decided (`--let-expire` or `--revoke` given for an item decided otherwise is a `left` row named `E_V_ROTATE_DECIDED`, the item going as decided), and the list names them under `owed` (the other seat's under `owedOther`); a record that does not read is refused by name (`E_V_DOWN`, `downToken` `E_V_ROTATE_RECORD`). The cases in flight a seller's list names (`cases`) are read as the order page reads them, on each chain read: the local archive joined with the chain scan, every order not done, a case the buyer opened included; a chain whose orders do not read whole is named under `casesUnread` (`chainId`, `name`, `why`) beside what was read, and the rotation goes on.
- `seller-payout-set`: Sets the payout address for a key (entered twice, EIP-55 checked). It applies to terms signed afterwards, and `resignsPending` says whether listed products now need re-signing.
- `seller-payout-show`: Shows the stored payout address for a key.
- `seller-home-stand`: Reports whether this data root is writable: whether it is a read-only mirror and how stale it is, whether another instance on this machine holds its writer lock, whether its writer mark names another machine (`otherMachine`, that machine's mark), and whether its writer mark does not read (`markUnread`, why; read only, the mark left as it is).
- `seller-terms-build`: Assembles a terms document from a machine-readable block file (`--block`): the opening fence, the block and the closing fence, nothing outside them (`eravon.terms/1` §2.2); checks it with the terms reader, stores it and optionally writes it to `--out`. It answers the fees each candidate charges on that amount (`fees`, priced as `seller-product-save` prices them, each candidate's quote read now and kept only where it is the quote the document names) and keeps them on the stored record (`feesShown`); where the chain does not read, `fees` is empty and `feesWhy` says the board post checks them again.
- `seller-terms-hash`: Answers the terms hash of a terms document file.
- `seller-history`: A record's whole history on this chain (`eravon.link/1` §6.5) read off the chain's own records: `--who` names the record (a buyer, a judge, a guild, another seller), this seat's key without it.
- `seller-terms-check`: Validates a terms document and answers its key facts: chain id, expiry, nonce, seller key, the amount and the counts of judges, guilds and ladder rungs.
- `seller-offer-sign`: Signs the offer digest for every candidate of a terms document and stores the signatures, answering and keeping the fees as `seller-terms-build` does; it signs what it is given, and the fees are checked at the board post. With `--export-proposal` it writes a company proposal holding one `consent` per offer instead of signing.
- `seller-link-encode`: Validates a listing file and encodes it as link text.
- `seller-link-decode`: Decodes link text (`eravon://open?e=…`) and answers the link document it carries: its chain, the transaction that posted the document and the document's hash.
- `seller-receipt-paste`: Binds a buyer receipt to its listing (`--listing`) and terms (`--terms`; a receipt read in the form of the listing's generation: a past generation's receipt carries no `prev`, and is kept with the zero one), derives the budget address and case id, and records the order with its `openBy`; a later stage of a series is checked against its stage before on the chain, the candidate's quote read through the registry (`--registry`); a receipt that fails the Stages rule of `eravon.link/1` §10 is refused and nothing kept (`E_WATCH_SERIES`). `--listing` and `--terms` go together: given neither, the listing and terms are the version in this machine's goods archive with the receipt's `termsHash`, as the desktop's "Paste receipt" takes them (none there is refused, `E_WATCH_ARCHIVE`); one alone is refused naming the other.
- `seller-watch`: Reads whether an order's budget address holds the full amount. `--id` polls one stored order and `--scan true` runs the startup scan over stored orders; each round asks the checks at the act (`--registry`) before the case is opened, and with `--send true` a funded order is opened on the spot (the deployment, then `init` from the seller key) or an expired one's money returned. `--open-by` gives the order's `openBy`; `--price-feed` adds one live price feed read.
- `seller-deploy`: Opens the case of the order record `--id` through its watch round: the consent, funds, window `min(expiry, openBy)` and verifier gates and the checks at the act (`--registry`), then the instance deployment (anyone may send it) and `init` sent from the seller key itself, never merged; sends them with `--send true`, whatever the desktop's automatic opening says (`--auto-open`: this verb is the seller's own act). With `--export-proposal` (a company seller) it exports the opening as one company proposal instead: the public deployer call where the instance has no code yet, then `init`, both called by the company directly, the order's listing and receipt attached, checked against the buyer key the receipt names; a guild order, or other code at the budget address, is refused by name and nothing is sent. An order made under a past generation's listing opens nothing, with or without it (`E_A1_PAST_LISTING`, section 4).
- `seller-expire`: For the order record `--id` whose window `min(expiry, openBy)` has passed, or whose document was revoked, without a case being opened: builds the instance deployment where it has no code and the expiry-branch call that returns the money to the buyer's payout; sends them with `--send true`.
- `seller-claim`: Builds the delivery manifest the order page's delivery builds (`--manifest-dir`, optional, read recursively; a `--note` alone makes a manifest of no files; neither is `E_DELIVER_EMPTY`; names relative to it, junk a manifest never lists such as `.DS_Store` skipped, a blank `--note` left out, the subject the order's own instance and case) and, with `--kit`, a ZIKARON disclosure kit found where this identity's settings say ZIKARON is (refused `E_S9_ZK_OFF` while the settings switch the link off), then builds or sends `claimDelivery` with the manifest hash. When it sent the claim it answers `handOver`: the claim's block, the finalized block, and `ready` (the claim's block is finalized, so the goods can be handed over); one that cannot be read answers its refusal's `name` and `detail` there, the claim still answered as sent.
- `seller-refund`: Builds or sends the seller's unilateral `refund`.
- `seller-settle-offer`: Signs a settlement offer (buyer share in basis points, expiry) and posts it on the board under the case id (`post`, with `--send true`); a full refund is refused (the seller's refund is the way). The offer is recorded on the local order when one exists. With `--export-proposal` it exports one company proposal that registers `consent` for the settlement digest and posts the offer on the board under the case id from the company (`post.inProposal`); this seat posts nothing for it.
- `seller-settle`: Checks the buyer's settlement signature against the instance (it must recover to the buyer's current key, the recorded key on a past generation's instance, or the key the record moved from, whose slot then goes empty and stands only on the buyer's registration), then builds or sends `settle` with both signatures; an empty `--sig-buyer` stands on the registration likewise.
- `seller-confirm-bysig`: Checks the buyer's confirm signature (`--sig`) against the instance and relays it as `confirmBySig`; the signature must recover to the buyer's current key (the recorded key on a past generation's instance), a key the buyer's record moved from refused by name (`E_PASTE_SIGNER`).
- `seller-commit`: Builds or sends `commit` with an evidence manifest hash (`--manifest`, or computed from `--manifest-file`).
- `seller-sweep`: Builds or sends `sweep`, which pays tokens that reached the instance after the case ended to `--who`.
- `seller-dossier-export`: The export page's case dossier as a verb: the order's dossier into `--out`, the chain comparison and the self-check run first (the same as `seller-export --tab dossier`). Every row comes from the chain (the board post, the instance's events, transfers in, the creation, the logic's consents, revocation and vault binding, each transaction's own call); a receipt the seller never received is rebuilt from the `init`; a dossier that cannot be made whole is refused by name (`E_S7_NOT_WHOLE` under `E_V_DOWN`), saying what is missing. The answer is the export page's result block: a comparison that could not be read (`report`) and a compliance page that was not written (`compliance`) each answer their refusal's `name` and `detail`, never left out.
- `seller-statement-export`: The export page's statement as a verb: the order's statement and its compliance page into `--out` (the same as `seller-export --tab statement`).
- `seller-advance`: Builds or sends `advance`, which stamps an expired seat on a case (`--case`, `--seat`) so the case moves on; refused `E_DISPUTE_ADVANCE_NOT_DUE` while no clock of the case has run out by the chain head's time (the seat's own as `advanceOf` answers it, T2 after the seat resigned, the venue's draw clock), the one judgement the order pages ask; nothing is built or sent.
- `seller-redraw`: Builds or sends the guild track `redraw` with the panel the case froze, read from the instance (the one builder the rounds draw by); refused `E_DISPUTE_DRAW_NOT_DUE` while no draw is due; `--member` and `--amanah`, where given, must be that panel's own in its order (`E_DISPUTE_DRAW_GIVEN` otherwise).
- `seller-zikaron-status`: Probes, read-only, for a ZIKARON machine directory where this identity's settings say it is (`--machine` overrides the folder they name) and answers where it is, which discovery layer found it and how many disclosure kits it has. Absence is an answer with `absent` set; with the link switched off in settings nothing is probed (`absent` `E_S9_ZK_OFF`). The settings are sealed: the vault must be open.
- `seller-zikaron-kits`: Lists the ZIKARON disclosure kits, read-only, found as `seller-zikaron-status` finds them. Absence is an answer with `absent` set.
- `seller-product-new`: Saves a product through the goods write gate (same code path as `product-save`).
- `seller-product-edit`: Saves a product through the goods write gate (same code path as `product-save`).
- `seller-product-save`: Saves a product's draft: the draft comes from `--draft-file` or disk, and `--title`, `--price`, `--note` and the window cells each change one field. Nothing is signed and no link is built. `fees` is each candidate's judge fee P, litigation fee `lf` and seller deposit D at the product's price (a reference-currency quote converted now from its price feeds, `pricedAtOpen`, and fixed when the case opens); the save records them as the fees shown.
- `seller-product-publish`: Saves as `seller-product-save`, then with nothing missing generates the terms and, only where each candidate's quote and the price are those of the `fees` the product's last save answered (else `E_GOODS_FEES_UNSEEN`, nothing written), pre-signs each candidate's offer and builds the listing. With `--passcode` it signs at once; with `--send true` the listing goes on the board from the seller key at once and the link is the post's (`eravon://open?e=`); otherwise the post waits as the `post` to-do and its bytes are handed over.
- `seller-product-list`: Lists stored products on the chain the key's home is on (or the chain `--chain` names), optionally filtered by draft state (`--draft`): those of the key and of every former key it took over by rotation, as the desktop's goods table lists them. A product belongs to one chain, recorded on it as `chainId` when it is first saved (the home's chain then; a draft too); a product from before that record takes its chain from its current listing, and a draft from before it is listed on every chain until it is saved once.
- Every product verb that takes `--id` (`seller-product-edit`, `seller-product-save`, `seller-product-publish`, `seller-product-show`, `seller-product-live`, `seller-product-qr`, `seller-product-listed`, `seller-product-post`, `seller-product-revoke`, `seller-product-delete`, `seller-product-export-proposal`) refuses a product of another chain than the home's before it reads, writes or sends anything for it: `reason=E_V_DOWN`, `downToken` `E_GOODS_OTHER_CHAIN`, the detail naming the chain the product is on and the home's.
- `seller-product-show`: Shows one stored product record (`--id`), from the key or the former key whose archive holds it.
- `seller-product-live`: Reads back a product's current draft field by field, including fields buyers do not see.
- `seller-product-link`: Builds a product's listing from its terms and the candidates' signatures and reads it back through the link reader; `--out` also writes the listing. The link itself comes only from the board post (`seller-product-post`).
- `seller-product-qr`: Writes the QR code PNG of a product's current payment link to `--out` when it fits the QR byte budget: byte mode, level L, smallest version, the mask of lowest penalty, and read back before it is handed out (`E_GOODS_QR_OVER` past the budget, `E_GOODS_QR_SELFCHECK` when the code drawn does not read back to the link; nothing written either way).
- `seller-product-resign`: Rebuilds a product's terms document (from `--block`) and signs the offers over the document it just built, in one step; each half answers its `fees` as `seller-terms-build` and `seller-offer-sign` do.
- `seller-candidate-add`: Adds a judge (by address) or a guild (by pointer) with a label to the candidate table.
- `seller-candidate-list`: Lists the candidate table (`candidates`, the four cells kept on this machine) and the judges and guilds page's rows (`rows`): each entry read again on the chain, with its pill and state, by the page's own build; an entry that does not read carries that refusal (`absent`) and the table is listed whole. Read on the nodes the command names, else the seat's own, in the registries `--registry` names, else the network's; without nodes every row says so.
- `seller-candidate-show`: Shows one candidate row and its detail as the page shows it (`detail`): the judge's or guild's document as read, the address walk (`trail`, `attempts`), and whether each address it shows carries code (`codes`).
- `seller-complaint-open`: Where a complaint about the seated judge of the order `--instance` goes, as the order page's complaint sheet reads it (`complaint`): the deal's pool guild at the address its record moved to, or every guild whose current roster lists the judge, each with its card; read on the nodes and registries the command names, else the seat's own. Refused by the sheet's names: no judge seated (`E_COMPLAINT_SEAT`), a company's order (`E_COMPLAINT_SIGNER`), a listing that does not read (`E_COMPLAINT_LISTING`), a retired guild.
- `seller-complaint-write`: Signs the complaint `--text` about the seated judge of the order `--instance` with this seat's key and writes one `eravon.complaint/1` file into `--out`, with each `--attach` (`kind:path`, the kind one of `dispatch`, `pass`, `audit-input`, `other`), to `--guild` where several guilds list the judge; answers the file (`file`) and the sheet. Nothing is sent: the party hands the file to the guild. Refused by the sheet's names, as `downToken`: those of `seller-complaint-open`, several guilds and none picked (`E_COMPLAINT_PICK`), no folder (`E_COMPLAINT_DIR`), no guild (`E_COMPLAINT_NO_GUILD`).
- `seller-candidate-remove`: Removes one candidate from the table.
- `seller-order-list`: Lists orders from the local archive joined with a chain scan, filtered by `--tab` (`active`, `done`, or all) and searched by `--q`, `--from` and `--to`.
- `seller-order-show`: Shows one order: overview, history, moments, fees, terms and the live `status()` row (its sixteen fields under the names the contract's `CaseStatus` gives them); while the order awaits the buyer's confirmation after a claim, `handOver` as `seller-claim` answers it, one that cannot be read answering its refusal's `name` and `detail` there and the rest of the order still shown. `detail` is the order card's five tabs as the order page answers them, from one read and one build (the terms' text is the page's only, when laid open there); where this identity's keys do not read, the dispute tab is absent and the refusal is `said`, as on the page.
- `seller-vault-rename`: Renames one of this seat's keys; the label is taken as given (the family's rename checks none).
- `seller-seat-set`: Lays this seat out for a key, as the first run's seat choice does: the seat marked ready, its records born, the key made the seat's current one. Without `--address` the key is the seat's current one, else the primary identity's own key in this seat. A home not made yet is made on the network `--chain` names, else on the head row of the known network table; a `--chain` no known network lives on is refused as a malformed setting before anything is written.
- `seller-backup-export`: Writes a whole-machine backup into `--out` under `--file-passcode` (typed twice, at least eight characters); done on the desktop alone when it holds the data root.
- `seller-backup-restore`: Restores a whole-machine backup over this machine, the passcode just checked sealing the new vault; it takes the writer's handle first, so while the desktop holds the data root it is refused (`E_STORE_LOCKED`) and done on the desktop.
- `seller-settings-endpoints`: Replaces the key's endpoint table on the network the home is on (its identity settings' chain id, the head row's (mainnet) when none) with the nodes typed in `--nodes`, each checked as the endpoint table takes it; the other networks' nodes stay.
- `seller-settings-network`: Puts the key's home on the known network `--chain` names (mainnet or Sepolia), as the settings page's network switch does; each network's nodes stay as they were; a chain id that names no known network is refused by name (`E_V_DOWN`, `downToken` `E_S9_NETWORK_UNKNOWN`) and nothing is written.
- `seller-settings-zikaron`: Sets the ZIKARON machine folder (empty: found automatically).
- `seller-settings-zikaron-link`: Turns the ZIKARON link on or off.
- `seller-settings-zone`: Sets the key's time zone.
- `seller-settings-cli-path`: Puts this command line on the path, or takes it off.
- `seller-settings-proxy`: Sets this machine's way out: the system's, none, or a proxy address.
- `seller-settings-token-add`: Adds a token to the machine's table, its decimals read on chain; a contract that answers no `decimals()` takes `--decimals`. Refused while repeated, without code, or malformed.
- `seller-settings-token-remove`: Removes a token from the machine's table; refused while a product or draft settles in it.
- `seller-settings-token-decimals`: Types the decimals of a token whose decimals are hand-typed or still pending.
- `seller-settings-company`: Turns company mode on for `--company` once the company opens (its three views and identities read on chain), or off (the address kept).
- `seller-settings-time-check`: Turns the time verification on or off.
- `seller-settings-past-cases`: Turns the past-generation switch on or off (`--on true|false`, the whole machine's: both seats and every identity, the settings page's **Show past contracts**): with it on, a case made under an earlier generation of the standard is listed and written in its generation's form.
- `seller-note-handle`: Marks a reminder handled.
- `seller-export`: The export page as a verb: an order's case dossier (chain comparison and self-check first) or its statement with the compliance page, into `--out`, answering the page's result block (as `seller-dossier-export`).
- `seller-seal`: Seals an evidence manifest this seat committed or claimed for the order (`--manifest`, or `--manifest-file`) to the judge seated in its open case, as the order page's judge card does: the judge read live, the recipient picked from the ledger its document names, the sealed files written into `--out`; nothing is sent. No judge seated (`downToken` `E_JUDGE_NONE`), a manifest this seat did not keep for the order (`E_EVIDENCE_NOT_KEPT`) or no single recipient is refused by name (`E_V_DOWN`) and nothing is written.
- `seller-direct-check`: Checks one of this key's direct sends whose end is not known: its receipt (`included`, `reverted`), else the void rule (`void`, or `submitted` while in flight).
- `seller-direct-give-up`: Gives one of this key's direct sends up, only when the void rule says it can never be included (`E_WATCH_NOT_VOID` otherwise).
- `seller-payways-set`: Saves the case-opening settings as one edit: open automatically (`--auto-open`), the opening window (`--open-window`, seconds), whether the buyer may open (`--buyer-may-open`), the vault address (`--fund`, which also turns `--fund-own` off) and whether the seller key is its own vault (`--fund-own`; never set, it is on while no other vault is saved). `saved` gives `fund` (the address saved), `fundOwn` and `vault` (the vault in effect: the seller key while `fundOwn` is on). They apply to terms generated afterwards; documents on sale under another vault are marked to re-sign.
- `seller-fund-check`: The vault's state for this seller key (with `--company`, the company and its wallet) on `--token`: bound on the logic, balance, allowance, and the deposit it stands now (`min(balance, allowance)`, one allowance for every order); with `--id` the order's deposit and how many such orders it stands; hints for a large deposit while buyers may open and for documents of another standard.
- `seller-fund-setup`: The vault's two transactions, from the vault straight to the token and the logic: the allowance `--amount` (from zero first when another nonzero one stands) and `acceptFunding(sellerKey)` unless already bound. Sent with `--send true` when the vault is the seller key itself (allowance only) or a key this vault holds that is no seller key; otherwise handed over for the vault's own wallet. With `--export-proposal` (a company seller, `--company` or the setting) the vault is the company wallet and the two go out as two company proposals: `wallet.allow(token, logic, …)` (zero first where needed, in the one proposal) at the path given, and `wallet.fund(logic)` beside it as `fund-<file name>`.
- `seller-candidate-rename`: Renames a candidate.
- `seller-product-listed`: Lists a product, or takes it off this machine's list (on chain, `seller-product-revoke`).
- `seller-product-post`: Posts a live version's listing on the board from the seller key (`post(termsHash, listing)`), reads it back (agreed receipt, board code, both topics) and answers the link `eravon://open?e=`; without `--send true` the call's bytes are handed over. Before either, the fees signed into the version are checked against those the seller was shown (`feesSigned` against `feesShown`, the same check a publish asks); a mismatch, or either never recorded, is refused as `E_GOODS_FEES_UNSEEN` and nothing is posted.
- `seller-product-revoke`: Revokes a version's terms on chain from the seller key (`revoke(termsHash)`) and reads it back as revoked; goods kept under a key this seat took over by rotation are revoked under that former key, from this seat's key, its current one; the version is off the list from then. Without `--send true` the call's bytes are handed over. A company's version is refused by name: its revocation is a company proposal, made on the desktop. The post and its read-back go through the nodes this command line names (`--endpoint`, `--table`, `--roots`), as every send does.
- `seller-product-delete`: Deletes a draft; a published product is refused (take it off the list instead).
- `seller-product-export-proposal`: Exports a product's company proposal into `--out`; with the time check off and not enough, the shortfall is answered beside the file.
- `seller-pending-bump`: Raises the fees of an order's pending transaction, at its nonce; an `init` is asked the checks at the act again first (`--registry`). An order made under a past generation's listing is refused (`E_A1_PAST_LISTING`, section 4).
- `seller-pending-void`: Gives an order's pending transaction up, only when it can never be included. An order made under a past generation's listing is refused (`E_A1_PAST_LISTING`, section 4).
- `seller-order-label`: Labels a buyer on this seat's orders.
- `seller-deliver-save`: Saves an order's delivered originals into `--out`, each checked against its sha256. A delivery record whose manifest does not read back is refused under the manifest check's name, and nothing is written.
- `buyer-vault-init`: With no vault, creates one with a mnemonic primary identity from `--phrase` (files sealed under a key store that is gone moved aside first, said as `seller-vault-init` says it); with a vault, lays the buyer seat out as `buyer-seat-set` does, for the current identity's own buyer key (the primary identity's where the current one holds none), so the seat's key is one the words recover; a new vault's buyer home is made on the network `--chain` names, as `seller-vault-init` says; a key handed in (`--key`) is refused by name.
- `buyer-vault-import`: Same as `buyer-vault-init`.
- `buyer-vault-derive`: Answers the derived address and derivation path for a role. No private key appears in the answer.
- `buyer-vault-lock`: Zeroes the master key held by this process and answers the vault door state and the wrong-passcode count. Each command is its own process, so this reports the state after locking.
- `buyer-vault-unlock`: Checks the passcode, unlocks the vault and answers what was opened and the wrong-passcode count.
- `buyer-vault-passcode`: Changes the vault passcode (`--new-passcode`, repeated in `--again`) after checking the current one.
- `buyer-vault-recover`: Recovers the primary identity from its mnemonic (`--phrase`) and sets a new passcode.
- `buyer-vault-list`: Lists the identities in the vault, whether it is locked, and the wrong-passcode count.
- `buyer-vault-accounts`: Lists this seat's accounts, each identity by its key in office, and its active key. No private keys.
- `buyer-vault-backup`: Writes an identity's 32-byte private key as a keystore V3 backup key file (scrypt, aes-128-ctr; for a mnemonic identity, the private key of its address) into the `--out` directory, readable by its owner only and protected by a file passcode entered twice; the file is read back before the answer, and `landed` is true only when the read-back form is compliant and states this address (else `E_VAULT_BACKUP_NOT_LANDED`).
- `buyer-vault-import-words`: Imports an existing mnemonic (`--phrase`) as a secondary identity of this seat.
- `buyer-vault-new-key`: Generates a new mnemonic key as a secondary identity of this seat. The twelve words appear in this answer only and are not written to disk or traces.
- `buyer-vault-phrase`: Shows an identity's mnemonic after a fresh passcode check.
- `buyer-vault-rebuild`: Reopens the vault with the primary identity's backup key file (`--file`, `--file-passcode`) under a new passcode, for a data root whose vault's passcode is lost; a data root with no vault is refused by name (`E_VAULT_PARTY_KEY`: a key file enters no seat, `eravon.terms/1` §5.5). Reports how many other keys became unusable and whether that count is known. As the mnemonic route, it changes the passcode alone: every seat's active key stays the one it was. The global settings are read to be changed as every settings write reads them: a file that is not there is laid down again from the birth values with this seat ready; one that does not read is left as it is and said beside the answer (`trouble`, `E_STORE_UNREAD`).
- `buyer-vault-remove`: Removes a non-primary key after a passcode check (the primary is `PRIMARY_DELETE`). Its identity directory and order files stay on disk, so importing the same mnemonic again restores them.
- `buyer-vault-reset`: Makes a new identity (new words, or `--phrase`) and sets it as primary under the current passcode, as the identity page's "New identity" and "Set as primary" do; the former primary stays as a secondary identity and the passcode does not change (`vault-passcode` changes it). Answers the new address, and `phrase` with the words when they were made here (empty when given).
- `buyer-vault-restore`: Refuses a backup key file (`--file`, `--file-passcode`) by name whatever it holds (`E_VAULT_PARTY_KEY`: a key file enters no seat, `eravon.terms/1` §5.5); nothing is added. An identity comes back through its twelve words, a new key, or a whole-machine backup.
- `buyer-vault-switch`: Switches this seat's active key to `--address`; the identity's data directory follows the address.
- `buyer-vault-rotate`: Rotates this seat's key (`eravon.link/1` §10). Without `--send true` it lists what a rotation does; with it and `--continue true`, the key's record moves to a new key on the succession book of the network the seat's home is on (`declare` from the old key, `accede` from the new; a home's other networks are not walked) and the new key registers the old key's unsubmitted orders and offers; a chain that stops is a `left` row with its `chainId` and the chains after it still move, and once the new key has taken the record over on this machine the seat's key in office becomes the new key, in the identity's own row: the identity and its home stay, the accounts list as many rows as before with `current` on the new key, and, for an identity of recovery words, the new key's twelve words become the identity's words (for the primary identity, the words that recover the vault), while an identity of an adopted key changes to a new single key and is given no words (`phrase` left out; its backup no longer holds the key in office, `backupAgain` true: export its key file again or make a whole-machine backup again); both seats of a mnemonic identity change key together, each taking office once its own chains with nodes took the accession (a seat whose old key could not pay there keeps it in office, and the same run again hands it on), and the list is the lists the run hands on, seat by seat, joined: each seat's chains (`chains[].seat`), its paid orders, handed-out confirmations, offers and documents on sale (each with its `seat`) and both seats' transactions (`txs`, `txsAtMost`); the other seat with no chain to read is passed by as the run passes it by, and any other refusal of its list is listed under `refused`; a rotation that moved the record on some chains and not on others is finished by the same run again (and listed so without `--send true`), `old` then naming the former key and `new` the seat's key now; `--let-expire` and `--revoke` leave a paid order to its refund and take a product down instead of registering them, on either seat (a product taken down is recorded off sale); a funding wallet whose key is not here is listed with the `acceptFunding` call it sends; `--continue false` makes a new key only, added as an identity of its own that becomes current, as adding a key does. Left out, `--continue` is what the change stands at (`unfinished`, the identity page's judgement too): true where a change is left part way (a key made ready and not in office, new words waiting, a chain still on the former key, a balance still to move, an item decided and not landed), false otherwise. Where the new keys take office while the new words they were made from are not on this machine (its data restored from a whole-machine backup made part way), the run says so in `left` (`E_V_ROTATE_WORDS_GONE`): the identity's words and recovery seal stay the words before. `--export-proposal` with `--to` writes a company's two proposals after checking the book's state. The list names under `handed` each confirmation the old key handed out that nobody submitted: from the accession on it is consent no longer, and the order opens to the refund request again. Each chain is read by the identity's nodes there, with `--roots` and `--proxy` as every verb takes them; `--endpoint` or `--table` gives the nodes of the one chain `--chain` names in their place. Every transaction is sent with `--wait`, `--gas-limit`, `--max-fee` and `--priority-fee`. Once a chain's record has moved, what the old key holds there goes to the new key, less the transfer's fee (`swept`: `moved`, or `short` where the balance does not pay that fee, the old key then sending nothing); a chain whose balance has not yet gone is listed under `unswept` and finished by the same run again. A former key this vault no longer holds finishes nothing: its unmoved balance is listed under `stranded` and holds no later rotation back. A key whose record already moved on a chain is refused before a new key is made (`E_V_DOWN`, `downToken` `E_V_ROTATE_MOVED`). A new rotation while the seat's seller key holds any token is refused before anything is made or sent (`E_V_DOWN`, `downToken` `E_V_ROTATE_HELD`) unless `--leave-coins true` is given: the tokens then stay on the former key and the answer lists them under `leftOn` (moved back by `*-wallet-former-move`); a rotation left part way goes on. Nodes given with `--chain` naming another network than the home's are refused (`downToken` `E_V_ROTATE_OFF_NETWORK`), nothing listed or sent. Each chain is read and sent by the nodes of the seat's home, the one home before and after the key changes. On each chain where the record moved, what the rotation decides for each paid order and each offer (register, leave to its refund, take down) is kept with the new key before anything is sent there, and each item marked once it lands: while one has not landed, on this seat or on the identity's other seat, the rotation is unfinished, the same run again sends exactly those, as decided (`--let-expire` or `--revoke` given for an item decided otherwise is a `left` row named `E_V_ROTATE_DECIDED`, the item going as decided), and the list names them under `owed` (the other seat's under `owedOther`); a record that does not read is refused by name (`E_V_DOWN`, `downToken` `E_V_ROTATE_RECORD`).
- `buyer-payout-set`: Sets the payout address for a key (entered twice, EIP-55 checked). It applies to terms signed afterwards, and `resignsPending` says whether listed products now need re-signing.
- `buyer-payout-show`: Shows the stored payout address for a key.
- `buyer-home-stand`: Reports whether this data root is writable: whether it is a read-only mirror and how stale it is, whether another instance on this machine holds its writer lock, whether its writer mark names another machine (`otherMachine`, that machine's mark), and whether its writer mark does not read (`markUnread`, why; read only, the mark left as it is).
- `buyer-open`: Opens a link (`--link`, a file or link text): reads the board post it names (agreed receipt, board code, hash topic, and the key topic equal to the listing's terms hash), checks the terms, resolves pool candidates, runs the candidate gate, stores the listing and answers the offer facts, the checks at the act per candidate (`acts`; a deposit not standing is said, never a bar), the `openBy` an order signed now would carry, the hashed segments held, and the listing's own standing as the pay-link page reads it (`standing`: the family's book, the check before paying `PAYABLE`, the revocation, each candidate's opening by this buyer). A revoked document is refused. `--payout` is checked as every payout address is (EIP-55 where written in mixed case). `page` is the payment link page as the page reads it, on the same nodes: each step of the check sequence and each candidate with whether it can be chosen and why not, whether its fees are priced at opening (`pricedAtOpen`), the payment source's balance and the gap. `choosable` lists the candidates that can be chosen now: with an identity, those the page's `candidates[].choosable` says (a page that refuses whole lists none); without one (no page), those the candidate gate admits (`gate[].state`).
- `buyer-choose`: Picks a candidate from a link and hands over its quote hash and offer signature. A candidate that fails the candidate gate is refused.
- `buyer-history`: As `seller-history`, from the buyer seat: a seller's, a judge's or a guild's record before paying.
- `buyer-order-sign`: Signs the order for the chosen candidate with its `openBy` (`--open-by`, else `min(expiry, now + openWindow)`; one already past is refused), after the listing's own generation (a past one is `E_A1_PAST_LISTING`, section 4) and standing (`UNPLACED`, `SELLER_KEY_RETIRED`, `E_A1_REVOKED`, `E_P3_OFFER_RETIRED` refuse by name) and the checks at the act, read as every payer reads them (revoked, a stale price or any other refusal signs nothing; a deposit not standing or a stage before not yet paid is said in `depositShort`); the refund address `--payout` (default: the buyer key) is checked as every payout address is (EIP-55 where written in mixed case); a later stage's `prev` is this seat's own order for the stage before, nothing typed overriding it; derives the budget address and case id, writes the receipt and case pack (with the hashed segments' texts held, `segmentsMissing` naming the others; also to `--out-receipt` and `--out-pack` when given) and archives the order. With `--export-proposal` it writes a company proposal instead (deadlines T2, the offer `expiry` and the chosen candidate's T3, read from its quote through the act's one reading, go to the time check; a budget address where a case is already open is refused `E_P3_COMPANY_TAKEN`), answering the same `budget`, `instance`, `caseId`, `orderDigest`, `openBy` and `id` with the company members.
- `buyer-pay`: Transfers the settlement token to the budget address after a funds check; with `--id` (the order file) an order under a past generation's listing moves nothing (`E_A1_PAST_LISTING`, section 4), and the listing's own standing and the checks at the act stand first, read as every payer reads them (money moves where every gate passes, or where only the stage before is not yet paid: a later stage is funded now and opens once it is), and `--to` must be that order's budget address. Builds the transfer, or sends it with `--send true`.
- `buyer-deploy`: Opens the case of the order file `--id` from the buyer key, only where the terms let the buyer open (`buyerMayOpen`): the same gates and checks at the act as the seller's, the deployment, then `init` sent by the buyer key itself. Sends with `--send true`. An order whose `buyerKey` is not this seat's key (a company's) is refused (`E_V_COMPANY_PROPOSES`); `--export-proposal` writes the company's opening proposal instead. An order under a past generation's listing opens nothing, with or without it (`E_A1_PAST_LISTING`, section 4).
- `buyer-import`: Imports a case pack (`--pack`, the file holding it) under this seat's key; `--tx` rebuilds the order from on-chain calldata. The pack is archived.
- `buyer-list`: Lists the buyer's cases found by one chain scan over a block range on every key this seat's orders sit under (the order page's key set: this seat's identities and, with company mode on, the company address), plus the locally held orders under each of this seat's identities that are not on chain yet. The key set needs the vault open: locked is refused (`E_VAULT_LOCKED`). `rows` is the buyer orders page's table, as the page reads it: each order with its instance (the budget address before a case opens), state, series, actions now (`acts`) and, before its case opens, where its budget stands (`budget`, `preState`); an order whose case never opened and whose budget is emptied and can no longer open takes its state from that same reading (`expired`, or `revoked` where the seller took the document down), whatever was written locally, and lists under `--tab done` when that state is done; `--tab` (`active`, `done`, or both), `--q`, `--from` and `--to` filter it as the page does.
- `buyer-show`: Shows one instance: live `status()`, quoted fees and event history, and its row as the buyer orders page shows it (`row`: its actions now and, before its case opens, where its budget stands). `detail` is the order card's five tabs as the page answers them, from one read and one build: the fees tab's judge fee is zero once the judge earns nothing, and `mineFee`/`mineTxs` total the fees this order's own transactions paid, from the receipts this seat filed. Before its case opens there is no case to read: `agreement` and `status` are `null`, `feeQuoted` and `history` empty.
- `buyer-complaint-open`: Where a complaint about the seated judge of the order `--instance` goes, as the order page's complaint sheet reads it (`complaint`): the deal's pool guild at the address its record moved to, or every guild whose current roster lists the judge, each with its card; read on the nodes and registries the command names, else the seat's own. Refused by the sheet's names: no judge seated (`E_COMPLAINT_SEAT`), an order this seat holds read-only (`E_P6_READONLY`), a company's order (`E_COMPLAINT_SIGNER`), an order file that does not read (`E_COMPLAINT_LISTING`), a retired guild.
- `buyer-complaint-write`: Signs the complaint `--text` about the seated judge of the order `--instance` with this seat's key and writes one `eravon.complaint/1` file into `--out`, with each `--attach` (`kind:path`, the kind one of `dispatch`, `pass`, `audit-input`, `other`), to `--guild` where several guilds list the judge; answers the file (`file`) and the sheet. Nothing is sent: the party hands the file to the guild. Refused by the sheet's names, as `downToken`: those of `buyer-complaint-open`, several guilds and none picked (`E_COMPLAINT_PICK`), no folder (`E_COMPLAINT_DIR`), no guild (`E_COMPLAINT_NO_GUILD`).
- `buyer-confirm`: Builds or sends `confirm`. With `--passcode` it also produces a signed `confirmBySig` for the seller to submit (a signed form is sent only by the seller's or the buyer's current key, `NotParty` otherwise), and records on the order file that it was handed out (the order then reads "confirmed, awaiting submission").
- `buyer-cancel`: Cancels the order file `--id` before its case opens: the instance's deployment where it has no code, then `cancel` from the buyer key; the whole budget goes back to the buyer's payout. A case already open is refused by name with the way out.
- `buyer-attach`: Drops in the private text of a hashed segment (`--segment goods` or `delivery`, `--file`) for the listing `--link` names; its sha256 must be the terms' hash. Kept for the next `order-sign`; with `--id` an order already signed has its pack written again with it.
- `buyer-offers`: The settlement offers posted on the board under the case of `--instance`, bound to that instance and its seller, each with whether its expiry still runs and its document for `settle-sign`.
- `buyer-dispute`: Requests the refund (no rung: the judge rules over the whole ladder), only while the case awaits confirmation (Claimed, inside T2) and only while this seat has not handed out its confirmation (`E_P6_HANDED`, the order page's judgment): the litigation fee still owed (read live, in the order's token, as the order page reads it; refused `E_P6_SHORT` with the shortfall where the key holds less) goes from the current key to the instance first, then `dispute`; `--passcode` adds a signed `disputeBySig` for the seller to submit (sent only by a party's current key), and `--pull true` tops up the fee by permit or approve from the frozen `buyerKey`'s address, the one the contract pulls from, the fee and its token read the same way (`--amount` and `--token` may be left out; given, they must be what was read, `E_P6_FEE_GIVEN` otherwise); where a fee is owed and this seat's key is not that one (the record moved), `E_P6_PULL_KEY` (the transfer-first route stands).
- `buyer-settle-sign`: Countersigns a settlement offer (`--settle`: the file holding it, or link text naming the offer posted on the board, read as the order page reads its settlement link; a link naming a listing is refused `E_P6_SETTLE_FORM`) and answers the settlement with both signatures, after the one check the order page's offer takes: bound to this order through its order file, or, where this home holds none, against the chain's instance and the seller key the case opened under; an expired offer refused (`E_P6_SETTLE_EXPIRED`); an empty seller slot through the settlement consent gate (`E_P6_SETTLE_GATE`).
- `buyer-settle`: Builds or sends `settle` for a settlement offer (`--settle`, as `buyer-settle-sign` reads it), after the check `buyer-settle-sign` takes: by signature, the order's `buyerKey` (`--address`, the current key when absent) signs and the current key sends; with `--by-call true`, by call, the `buyerKey` sends itself and is refused `E_P6_BY_CALL_KEY` unless it is the current key. The order page's submission runs the same function.
- `buyer-commit`: Builds or sends `commit` with an evidence manifest hash (`--manifest`, or computed from `--manifest-file`).
- `buyer-advance`: Builds or sends `advance`, which stamps an expired seat on a case (`--case`, `--seat`) so the case moves on; refused `E_DISPUTE_ADVANCE_NOT_DUE` while no clock of the case has run out by the chain head's time (the seat's own as `advanceOf` answers it, T2 after the seat resigned, the venue's draw clock), the one judgement the order pages ask; nothing is built or sent.
- `buyer-redraw`: Builds or sends the guild track `redraw` with the panel the case froze, read from the instance (the one builder the rounds draw by); refused `E_DISPUTE_DRAW_NOT_DUE` while no draw is due; `--member` and `--amanah`, where given, must be that panel's own in its order (`E_DISPUTE_DRAW_GIVEN` otherwise).
- `buyer-sweep`: Builds or sends `sweep` to the case's refund address (`buyerPayout`, from the chain, else the order file), for the order's token unless `--token` names another; what belongs to the buyer is read as the order page reads it, and nothing is refused by name (`E_P6_NOTHING`); `--who`, where given, must be that refund address (`E_P6_SWEEP_WHO`).
- `buyer-withdraw-to`: Transfers the settlement token from the buyer key to `--to` (the whole balance without `--amount`) after the wallet page's checks (`--to` checked as a payout address is, EIP-55 where written in mixed case; an amount of zero refused `E_P7_AMOUNT`) and a funds check.
- `buyer-wallet-balance`: Reads the buyer key's balance of `--token`, or its native balance without it; without `--address` it also names each former key of the seat whose balance of it can move to the key in office (`formers`: a refund to an order signed before a key change lands on that order's former key; a token above zero, ETH above the fee of its own transfer, or a balance that does not read, named with `why`), which `wallet-send --address <former key>` moves on. ETH short of its own transfer's fee is not listed.
- `buyer-wallet-send`: Same as `withdraw-to`: transfers a token from the buyer key to `--to`, after the same checks.
- `seller-wallet-send`: As `buyer-wallet-send`, from the seller key; `--to-again` must repeat `--to`.
- `seller-wallet-former-move`: As `buyer-wallet-former-move`, for the seller seat.
- `buyer-wallet-former-move`: Moves what a former key of the seat holds (`--former`, as `wallet-balance` lists it under `formers`) to the key in office (`--address`, else the seat's active key), the same move as the wallet page's "move to the current key": the `--token` it holds, whole, its fee paid by the key in office, then its ETH less its own transfer's fee (what is left less than that fee stays). Each transfer is sent only once the chain took the one before. A key that is not a former key of this seat, or one with nothing to move, is refused by name with nothing sent; without `--send true` it says what it would move.
- `buyer-wallet-tx`: Reads one transaction by hash (`--tx`) and answers its block, sender, recipient and value.
- `buyer-expire`: For the order file `--id` whose window `min(expiry, openBy)` has passed, or whose document was revoked, without a case being opened: builds the instance deployment where it has no code and the expiry-branch call that returns the money to the buyer's payout; sends them with `--send true`.
- `buyer-vault-rename`: Renames one of this seat's keys; the label is taken as given (the family's rename checks none).
- `buyer-seat-set`: Lays this seat out for a key, as the first run's seat choice does: the seat marked ready, its records born, the key made the seat's current one. Without `--address` the key is the seat's current one, else the primary identity's own key in this seat. A home not made yet is made on the network `--chain` names, else on the head row of the known network table; a `--chain` no known network lives on is refused as a malformed setting before anything is written.
- `buyer-backup-export`: Writes a whole-machine backup into `--out` under `--file-passcode` (typed twice, at least eight characters); done on the desktop alone when it holds the data root.
- `buyer-backup-restore`: Restores a whole-machine backup over this machine, the passcode just checked sealing the new vault; it takes the writer's handle first, so while the desktop holds the data root it is refused (`E_STORE_LOCKED`) and done on the desktop.
- `buyer-settings-endpoints`: Replaces the key's endpoint table on the network the home is on (its identity settings' chain id, the head row's (mainnet) when none) with the nodes typed in `--nodes`, each checked as the endpoint table takes it; the other networks' nodes stay.
- `buyer-settings-network`: Puts the key's home on the known network `--chain` names (mainnet or Sepolia), as the settings page's network switch does; each network's nodes stay as they were; a chain id that names no known network is refused by name (`E_V_DOWN`, `downToken` `E_S9_NETWORK_UNKNOWN`) and nothing is written.
- `buyer-settings-zikaron`: Sets the ZIKARON machine folder (empty: found automatically).
- `buyer-settings-zikaron-link`: Turns the ZIKARON link on or off.
- `buyer-settings-zone`: Sets the key's time zone.
- `buyer-settings-cli-path`: Puts this command line on the path, or takes it off.
- `buyer-settings-proxy`: Sets this machine's way out: the system's, none, or a proxy address.
- `buyer-settings-token-add`: Adds a token to the machine's table, its decimals read on chain; a contract that answers no `decimals()` takes `--decimals`. Refused while repeated, without code, or malformed.
- `buyer-settings-token-remove`: Removes a token from the machine's table; refused while a product or draft settles in it.
- `buyer-settings-token-decimals`: Types the decimals of a token whose decimals are hand-typed or still pending.
- `buyer-settings-company`: Turns company mode on for `--company` once the company opens (its three views and identities read on chain), or off (the address kept).
- `buyer-settings-time-check`: Turns the time verification on or off.
- `buyer-settings-past-cases`: Turns the past-generation switch on or off (`--on true|false`, the whole machine's: both seats and every identity, the settings page's **Show past contracts**): with it on, a case made under an earlier generation of the standard is listed and written in its generation's form.
- `buyer-note-handle`: Marks a reminder handled.
- `buyer-export`: The export page as a verb: an order's case dossier (chain comparison and self-check first) or its statement with the compliance page, into `--out`, answering the page's result block (as `seller-dossier-export`).
- `buyer-seal`: Seals an evidence manifest this seat committed or claimed for the order (`--manifest`, or `--manifest-file`) to the judge seated in its open case, as the order page's judge card does: the judge read live, the recipient picked from the ledger its document names, the sealed files written into `--out`; nothing is sent. No judge seated (`downToken` `E_JUDGE_NONE`), a manifest this seat did not keep for the order (`E_EVIDENCE_NOT_KEPT`) or no single recipient is refused by name (`E_V_DOWN`) and nothing is written.
- `buyer-direct-check`: Checks one of this key's direct sends whose end is not known: its receipt (`included`, `reverted`), else the void rule (`void`, or `submitted` while in flight).
- `buyer-direct-give-up`: Gives one of this key's direct sends up, only when the void rule says it can never be included (`E_WATCH_NOT_VOID` otherwise).

## 7 · Closed table of output keys

`ok` `reason` `detail` `dropped` `token` `index` `state` `entryId` `entryType` `seq` `prev` `author`
`address` `privkey` `ledger` `entries` `files` `kitId` `path` `fragment` `sources` `singleSource`
`singleSourceChains` `tx` `blockNumber` `payload` `count` `written`
`names` `value` `ablate` `absent` `accounts` `action` `addedAt` `agreement` `amanahHash` `amount`
`amountDecimals` `amountText` `amountWord` `args` `at` `available` `balance` `balanceDecimals` `balanceText`
`block` `bondToBuyer` `bookChainId` `bookCodeHash` `bound` `budget` `buyer` `buyerBps` `buyerKey` `buyerPaid`
`buyerPayout` `bySig` `bytes` `calendarBound` `calls` `candidate` `candidates` `cands` `caseId` `cases`
`chain` `chainId` `changed` `checked` `choosable` `codeHash` `company` `companyRefused` `companyRefusedDetail` `confirmWindow` `connected` `contents`
`contract` `created` `createdAt` `current` `data` `deadline` `deliveryNote` `deliveryWindow` `deployTx`
`description` `desktop` `digest` `dir` `done` `door` `downToken` `draft` `endpoint` `endpointCount`
`endpointSource` `endpoints` `endpointsFrom` `enough` `enrolled` `error` `expireTx` `expiry` `face` `failed`
`fee` `feeBearer` `feeQuoted` `feeSource` `fields` `file` `foreign` `from` `funded` `gap` `gapNote`
`gasLimit` `gasUsed` `gate` `gates` `grantScope` `grantText` `guild` `guilds` `hash` `history` `home`
`homeKept` `id` `identities` `importedKey` `init` `initTx` `instance` `item` `judge` `judgeFee` `judgePaid`
`judges` `kdfLogN` `kdfMs` `key` `kind` `kitFiles` `kitLink` `kits` `label` `ladder` `landed` `layer` `lf`
`lfHeld` `link` `linkState` `linkStateDetail` `localData` `locked` `logic` `manifest` `marked` `maxFee`
`mediaType` `members` `merged` `mirrorCutAt` `mirrorFrom` `missing`
`modules` `moments` `name` `native` `need` `needsSeller` `nonce` `note` `noteMd` `notice` `number` `offerSig`
`offers` `oldKept` `open` `opened` `opensWindow` `order` `orderDigest` `otherKeysCounted` `otherKeysLost`
`otherMachine` `out` `owner` `packLink` `page` `panelHash` `party` `passed` `paths` `payout` `pct`
`pending` `phrase` `placed` `pointer` `price` `priceAge` `priceAnswer` `priceDecimals` `priceFeed`
`priceFeedDoor` `priceFeedOwner` `priceGate` `priceUpdatedAt` `primary` `priorityFee` `product` `products`
`proposal` `proposalHash` `proxyCodeHash` `pull` `px` `qrBudget` `quote` `quoteHash` `rebuilt` `receipt`
`receiptText` `record` `recovered` `removed` `required` `resignsPending` `role` `rows` `rule`
`same` `say` `scheme` `seat` `secretFlags` `seller` `sellerBps` `sellerKey` `sellerPaid` `sellerPayout`
`sends` `sent` `sha256` `short` `sig` `sigBuyer` `sigSeller` `signatures` `spec` `stale` `status` `stored`
`storedWhy` `structural` `t1` `t2` `terminal` `terms` `termsHash` `termsState` `testBuild` `ticked` `time`
`timestamp` `to` `tokens` `trailingNewline` `transactions` `txHash` `txs` `type` `updatedAt` `uri` `url` `v`
`verb` `verdict` `verifierInitcode` `verifierStep` `version` `void` `waited` `wallet` `wasPrimary` `way`
`what` `who` `why` `words` `writable` `writes` `wrongCount` `wrote`
`on` `zone` `anchor` `decimals` `decimalsSource` `reminder` `tab` `counts` `selfcheck` `compliance` `saved` `listed` `timeShort` `gas` `t1h` `t1m` `t2h` `t2m`
`heldBy` `heldPid` `markUnread` `staleSays` `series` `stage` `stages` `pick` `recipient` `swept` `unswept` `stranded`
`owed` `owedOther` `txsAtMost` `how` `unkept`

336 members, matching `codes::Key` entry by entry; every member name an answer prints is in the table. Members inside
the objects a lower layer hands back whole (`receipt`, `status`, `product`, …) are that layer's own. The messages of
`mcp` are JSON-RPC and the Model Context Protocol's own (section 13), outside this table.

## 8 · Flags

All flags are long flags, and **every flag takes a value** (there are no boolean flags: `true` and `false` are
values). Where a flag may be repeated, this is stated per flag. **Each verb's own list of flags is closed**: a flag
outside that list is misuse.

**129 flags, matching the closed table of flag names in the code (`ALL_FLAGS` plus `MORE_FLAGS` in `verbs.rs`) entry by
entry**; of `MORE_FLAGS`, six are the file forms of the secret flags, each taken wherever its flag is
(`args::STANDS_FOR`), and one is `--desktop` (section 11).

| Flag | Value | When absent |
|---|---|---|
| `--address` | an account address (hex20): the identity the verb acts as or names | the seat's active key |
| `--advance` | `dispute`: which of the two forms the company export takes | the plain form |
| `--again` | the new value typed a second time; it must match (a secret: file form `--again-file`) | a named refusal (`E_V_ARG`) where the verb takes it |
| `--amanah` | hex32, repeatable: the frozen terms hashes of a guild roster | the frozen panel read from the instance |
| `--amount` | an amount in the token's smallest units | the whole balance (`withdraw-to`, `wallet-send`) or a named refusal |
| `--amount-text` | the same amount in whole tokens, converted by the token's decimals; with `--amount`, misuse | as `--amount` |
| `--attach` | an attachment to a complaint file, `kind:path` (`dispatch`, `pass`, `audit-input` or `other`), repeatable | none |
| `--auto-open` | `true` or `false`: whether the desktop's automatic rounds (the unlock's catch-up, the order page's scan and refresh) open the case once the budget address holds the full amount; off, the order waits for the order page's open key; `seller-watch --send true` and `seller-deploy` open regardless | the saved setting |
| `--block` | path to the terms block file | a named refusal |
| `--buyer` | a buyer's key address (hex20): whose orders the label names | a named refusal |
| `--buyer-bps` | the buyer's share in basis points | a named refusal |
| `--buyer-key` | the buyer's key address (hex20) | from the stored order |
| `--buyer-may-open` | `true` or `false`: whether the terms let the buyer open the case (`buyerMayOpen`) | the saved setting |
| `--buyer-payout` | the buyer's payout address (hex20) | from the stored order |
| `--by-call` | `true` submits a settlement by call (the buyer key sends it) instead of by signature | by signature |
| `--candidate` | a candidate: its index on the link, or a judge address or guild pointer for the candidate table | a named refusal |
| `--case` | the case id (hex32) or the case index on the instance | a named refusal |
| `--chain` | chain id; `settings-network`: the known network the key's home goes on (`1` mainnet, `11155111` Sepolia); `settings-endpoints`: the network the nodes are written for; `vault-rotate`: the chain `--endpoint` or `--table` gives the nodes of, which must be the network of the seat's home. Any other verb run directly keeps to it from start to end: a known network's nodes are that network's row in the home's settings (none there is refused by name, pointing at giving that network nodes or `--endpoint`), never the home's own network in its place; a chain no known network lives on is read by the home's nodes only where they answer that very chain (`E_CHAIN_WRONG` otherwise) | the network of the home the run is for (`--address`, else the seat's key in office), decided once before anything is read and kept for the whole run, the verbs that read no nodes and the nodes given by `--endpoint` or `--table` included |
| `--company` | the company address (hex20) | the identity's setting |
| `--continue` | `true` or `false`: a key rotation hands the record on (`true`) or makes a new key only | `false` |
| `--data` | path to the data root folder | misuse |
| `--decimals` | a token's decimals typed by hand: an integer from 0 to 77, for a contract that answers no `decimals()` | read on chain; a contract that answers none is refused as needing them |
| `--draft` | `true` or `false`: filter by draft state | every product |
| `--draft-file` | path to a product draft file | the draft on disk |
| `--endpoint` | an RPC endpoint URL, repeatable; never echoed (section 1) | `--table`, else the identity's stored endpoints |
| `--expiry` | expiry time in seconds | a named refusal |
| `--expiry-word` | an expiry given as a word the verb reads | `--expiry` |
| `--export-proposal` | path of the company proposal file to write instead of signing or sending | the verb signs or sends as itself |
| `--file` | path to the file the verb reads (terms document, listing, a hashed segment's text, backup key file, or a key pack to import) | a named refusal |
| `--file-passcode` | the passcode of a backup key file (a secret: file form `--file-passcode-file`) | a named refusal where the verb needs it |
| `--former` | a former key of the seat (hex20), as `wallet-balance` lists it under `formers` | a named refusal |
| `--from` | start time (seconds) of the order search | no lower bound |
| `--from-block` | first block of a chain scan | the identity's start block |
| `--fund` | the seller's vault address (hex20, the terms' `sellerFund`) | the saved setting |
| `--fund-own` | `true` or `false`: the seller key is its own vault | the saved setting |
| `--gas-limit` | gas limit of the transaction | one and a half times the agreed estimate, rounded up |
| `--guild` | the guild a complaint goes to (hex20), where several guilds list the judge | the only one; with several, a named refusal |
| `--guild-panel` | the guild's panel hash (hex32) | none |
| `--guild-seq` | the guild's roster sequence | none |
| `--guild-sig` | the guild's signature (hex65) | none |
| `--home` | path to the home ZIKARON is found under (`seller-claim` with `--kit`, `seller-zikaron-status`, `seller-zikaron-kits`) | a named refusal (`E_V_ARG`) |
| `--id` | a local record id (order, product, terms) | a new id where the verb makes one, else a named refusal |
| `--instance` | the case instance address (hex20) | a named refusal |
| `--judge-sig` | the judge's signature (hex65) | none |
| `--key` | a private key, sixty-four hex digits (a `0x` prefix is allowed), scalar in [1, n−1] (a secret: file form `--key-file`) | misuse (`E_KEY`) when malformed or out of range; a verb that adds a key refuses one given (`E_VAULT_PARTY_KEY`) and makes its own |
| `--kind` | `judge` or `guild` (candidate table) | a named refusal |
| `--kit` | path to a ZIKARON disclosure kit | no kit |
| `--label` | a label for the key or candidate | none |
| `--leave-coins` | `true` lets a key rotation go on while the seller key holds tokens, leaving them on the former key | `false` |
| `--let-expire` | a paid order (its id) a key rotation leaves to run out to its refund at `openBy` instead of registering it, repeatable | none |
| `--link` | a payment link: link text (`eravon://open?e=…`) or a file holding the link document; `seller-link-decode` takes the link text alone | a named refusal |
| `--listing` | path to a listing file (`eravon.listing/1`) | a named refusal |
| `--logic` | the logic contract address (hex20) | from the standard table |
| `--machine` | path to a ZIKARON machine folder, overriding the one this identity's settings name | the settings' folder, else found the way ZIKARON finds it |
| `--manifest` | an evidence manifest hash (hex32) | computed from `--manifest-file` |
| `--manifest-dir` | path to the folder the delivery manifest is built from | `seller-claim`: no files (a `--note` then stands alone); others: a named refusal |
| `--manifest-file` | path to an evidence manifest file | `--manifest` |
| `--max-fee` | max fee per gas, in wei | from the head block's base fee and recent tips |
| `--media-type` | the delivery's media type | none |
| `--member` | a roster member address (hex20), repeatable | the frozen panel read from the instance |
| `--new-passcode` | the new vault passcode (a secret: file form `--new-passcode-file`) | a named refusal where the verb needs it |
| `--nodes` | the endpoint table as typed: node addresses separated by spaces or commas | a named refusal |
| `--note` | prose | empty |
| `--now` | the current time in seconds (injected) | misuse |
| `--on` | `true` or `false`: a switch turned on or off | a named refusal |
| `--open-by` | the order's `openBy`, in seconds; on or before now is refused | `min(expiry, now + openWindow)` where the verb computes it, else a named refusal |
| `--open-window` | the opening window in seconds (`openWindow`, uint32), counted from the buyer's signature | the saved setting |
| `--out` | output path (a file; for `vault-backup`, a folder) | nothing written where the verb allows it, else a named refusal |
| `--out-pack` | path to write the case pack to | not written there |
| `--out-receipt` | path to write the receipt to | not written there |
| `--pack` | a case pack: a file holding it | a named refusal |
| `--passcode` | the vault passcode (a secret: file form `--passcode-file`) | the verb runs without opening the vault, or answers a named refusal when it needs it |
| `--payout` | a refund address (hex20; EIP-55 checked where written in mixed case) | the buyer key |
| `--phrase` | twelve recovery words (a secret: file form `--phrase-file`) | a named refusal where the verb needs it |
| `--price` | a price in the token's smallest units | unchanged |
| `--price-feed` | a price feed address (hex20) | no price reading |
| `--priority-fee` | priority fee per gas, in wei | from recent tips |
| `--proxy` | `system`, `none`, or one proxy address `scheme://[user[:password]@]host:port` with the scheme `http` (CONNECT), `https` (TLS to the proxy, its certificate verified, then CONNECT), `socks5` (or `socks5h`) or `socks4` (or `socks4a`: a user id, no password); credentials percent-encoded, each at most 255 bytes, given to the proxy that asks for them (HTTP Basic, SOCKS5 user name and password, the SOCKS4 user id) and never echoed; host names are resolved by the proxy. An endpoint on this machine always goes direct; with a proxy address, so do private (`10/8`, `172.16/12`, `192.168/16`), link-local (`169.254/16`, `fe80::/10`) and `.local` endpoints. A password written here is visible to other processes of this machine while the command runs. Any other word or address is misuse, never echoed. A read or send by the home's settings (the identity's nodes: neither `--endpoint` nor `--table` given) without it takes this machine's proxy setting instead, as the desktop takes it (with the vault locked, the system's settings): following the system there means the system's settings alone, never the terminal's proxy variables | `system`: the terminal's proxy variables when any of `https_proxy`, `http_proxy`, `all_proxy` (lower or upper case) is set, with `no_proxy`, as programs in a terminal take them, on every system; else the system's proxy settings: the configuration script at the address the system names (PAC: fetched directly, over `https` from anywhere or over `http` from this machine only (a literal loopback address or `localhost`; an `http` address elsewhere, or a redirect to one, is not fetched), at most 1 MiB within 5 s; run in a sandbox with an 8 MiB memory limit, a 512 KiB stack limit and a 2 s limit per run, its name lookups 1 s each within it), then the explicit proxies (macOS the network configuration; Windows the user's settings as the system answers them, the machine's under the per-machine policy; Linux KDE's or GSettings' stored settings, else `https_proxy`, `http_proxy`, `all_proxy`, `no_proxy`); automatic discovery (WPAD) is not read, a system with only that switched on counting as nothing set; a script that cannot be used leaves the explicit proxies, and its trouble has a name (`PAC_UNFETCHED`, `PAC_SCHEME`, `PAC_REMOTE_HTTP`, `PAC_TOO_LARGE`, `PAC_FAILED`, `PAC_TIMEOUT`, `PAC_MEMORY`, `PAC_NO_FUNCTION`, `PAC_ANSWER`); the ways a script names are tried in order until one opens (`SOCKS`: SOCKS5, then SOCKS4) |
| `--pull` | `true` or `false`: top up the litigation fee from the buyer key by permit or approve (`--amount` and `--token` may be left out) | `false` |
| `--q` | search text | no search |
| `--receipt` | a receipt: receipt text (`eravon-receipt:…`) or a file holding it | a named refusal |
| `--registry` | a candidate registry address (hex20), repeatable; read by the checks at the act and by the board readings | the literal registry slot |
| `--reminder` | a reminder's key, as the home and alerts pages list it | a named refusal |
| `--rest-keys` | A file of REST service keys, one `<service> <key>` a line (the service a REST row's host or its service's word: `etherscan`, `blockscout`, `etherscan-like`), blank lines and `#` lines left out; read once, never written to settings, never said back; a file that cannot be read, is not UTF-8, or holds a line of another shape is misuse naming the flag. Taken by every verb that takes `--endpoint`, and by `mcp`, which hands it on to every call whose verb takes it; the desktop takes the same file, read the same way, when its window is started with `ERAVON_REST_KEYS` naming it (a window opened with no environment, as from the Finder or the Start menu, has none), and a command run through the desktop is asked with it there | none: a REST row is asked with the machine settings' key for its service, or not at all |
| `--revoke` | a product (its id) a key rotation takes down (`revoke`) instead of registering its offers, repeatable | none |
| `--role` | a derivation role | a named refusal |
| `--roots` | path to a PEM file holding one root certificate, trusted for https beside the compiled-in table | the compiled-in table only |
| `--scan` | `true` or `false`: run the startup scan over stored orders | `false` |
| `--seat` | a seat name on the case | a named refusal |
| `--segment` | which hashed segment: `goods` or `delivery` | a named refusal |
| `--send` | `true` or `false`: sign and send, then wait for the receipt | `false`: the transaction is built and answered, not sent |
| `--series-id` | the series pick, as the goods page's series menu takes it (`eravon_goods::series::pick`): `new` (a new series whose id the product makes), `none` (one stage only), or the id of one of this seat's series (hex32), which fills in its number of stages and its next stage; any other id is refused by name (`E_V_DOWN`, `downToken` `E_GOODS_SERIES_UNKNOWN`) and nothing is saved | unchanged |
| `--settle` | a settlement offer: a file holding it, or link text (`eravon://open?e=…`) naming the offer posted on the board | a named refusal |
| `--sig` | a signature (hex65) | a named refusal |
| `--sig-buyer` | the buyer's signature (hex65) | a named refusal where the verb needs it |
| `--sig-seller` | the seller's signature (hex65) | a named refusal where the verb needs it |
| `--stage` | the product's stage in its series, from 1 | unchanged |
| `--stages` | the number of stages of its series | unchanged |
| `--t1` | the delivery window's days | 0 |
| `--t1h` | the delivery window's hours, 0 to 23 | 0 |
| `--t1m` | the delivery window's minutes, 0 to 59 | 0 |
| `--t2` | the confirmation window's days | 0 |
| `--t2h` | the confirmation window's hours, 0 to 23 | 0 |
| `--t2m` | the confirmation window's minutes, 0 to 59 | 0 |
| `--tab` | `active` or `done` (an order list); `dossier` or `statement` (an export) | every order; an export refuses |
| `--table` | path to an endpoint table file, repeatable | the identity's stored endpoints |
| `--terms` | path to a terms document (or a stored terms id) | a named refusal |
| `--text` | what a complaint says | a named refusal |
| `--time-check` | `on` or `off`: refuse a deadline shortfall against the company's objection window | the identity's setting |
| `--title` | prose | unchanged |
| `--to` | a recipient address (hex20; for a transfer out of a key, EIP-55 checked where written in mixed case); for `order-list`, the end time in seconds | a named refusal; for `order-list`, no upper bound |
| `--to-again` | `--to` typed a second time (`seller-wallet-send`) | a named refusal |
| `--to-block` | last block of a chain scan | the head |
| `--token` | a token address (hex20) | the native coin (`wallet-balance`) or the order's token |
| `--tx` | a transaction hash (hex32) | a named refusal |
| `--units-text` | whole-token form of an amount | the smallest-unit form |
| `--wait` | seconds to wait for the receipt; through the desktop while its 「命令行上链」 is queue only, seconds to wait for the person's approve or decline (section 11): taken by every verb whose request can wait on the card (the sending verbs and the verbs that always sign; run without `--desktop`, a verb that only signs has nothing to wait for and goes on as without it) | sixty seconds; through the desktop, none (`E_QUEUED` at once) |
| `--way` | this machine's way out: `system`, `none`, or a proxy address in the forms `--proxy` takes (credentials included, kept in the sealed machine settings); answered as written without its password, and a refused address is said without what stands before its `@` | a named refusal |
| `--who` | an address (hex20) the verb acts for or pays to | the seat's active key; for `buyer-sweep`, the case's refund address (given, it must be that address) |
| `--writer` | the writer name recorded in the store | `eravon` |
| `--zikaron-dir` | the ZIKARON machine folder; empty means it is found automatically | found automatically |
| `--zone` | a time zone by its written name | a named refusal |
| `--passcode-file` | path to a file holding the value of `--passcode` (section 1, rule 6); `mcp`: the key road's file, handed on to each tool whose verb opens the vault (section 13) | `--passcode` gives it; both given is misuse |
| `--new-passcode-file` | path to a file holding the value of `--new-passcode` (section 1, rule 6) | `--new-passcode` gives it; both given is misuse |
| `--file-passcode-file` | path to a file holding the value of `--file-passcode` (section 1, rule 6) | `--file-passcode` gives it; both given is misuse |
| `--again-file` | path to a file holding the value of `--again` (section 1, rule 6) | `--again` gives it; both given is misuse |
| `--phrase-file` | path to a file holding the value of `--phrase` (section 1, rule 6) | `--phrase` gives it; both given is misuse |
| `--key-file` | path to a file holding the private key as `--key` takes it (white space and line ends at either end dropped; section 1, rule 6) | `--key` gives it; both given is misuse naming both |
| `--desktop` | path to the data root the desktop holds: the verb is done by the running desktop through its door (section 11) | the verb runs here, on what its other flags name |

### Flags by verb

Each verb's closed list, as its row in `ACCEPTS` in `verbs.rs` names it. Most rows start from one of three shared
lists (`crate::verbwire`): `SHARED` (`data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain`
`logic` `passcode`), `SENDING` (those and `send` `wait` `gas-limit` `max-fee` `priority-fee`) and `LOCAL` (`SHARED` without
`passcode`). The last column is what a call must give (`verbs::required`): the shared list's `data` and `now`
where the row starts from one, then the row's own cells, each either one flag, or `one of` several (exactly one), or
`any of` several (at least one), in the order they are asked; a call that leaves a cell out is misuse (exit 2:
`E_ARGS` naming the flag, or the flags with the line "exactly one of these flags is wanted" / "at least one of these
flags is wanted"), refused by the one `close` before the verb runs. With `--desktop` (section 11) nothing is needed
beyond `--desktop`. `mcp` gives its tools the same cells (section 13).

| Verb | Flags it accepts | Must give |
|---|---|---|
| `contract` | none | none |
| `mcp` | `passcode-file` `rest-keys` | none |
| `seller-vault-init` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `label` `phrase` `desktop` | `data` `now` |
| `seller-vault-import` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `key` `label` `desktop` | `data` `now` |
| `seller-vault-derive` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `role` `desktop` | `data` `now` |
| `seller-vault-lock` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `seller-vault-unlock` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `desktop` | `data` `now` |
| `seller-vault-passcode` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `again` `new-passcode` `desktop` | `data` `now` |
| `seller-vault-recover` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `new-passcode` `phrase` `desktop` | `data` `now` |
| `seller-vault-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `seller-vault-accounts` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `desktop` | `data` `now` |
| `seller-vault-backup` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `file-passcode` `out` `desktop` | `data` `now` |
| `seller-vault-import-words` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `phrase` `desktop` | `data` `now` |
| `seller-vault-new-key` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `desktop` | `data` `now` |
| `seller-vault-phrase` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `seller-vault-rebuild` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `again` `file` `file-passcode` `label` `new-passcode` `desktop` | `data` `now` |
| `seller-vault-remove` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `seller-vault-reset` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `phrase` `desktop` | `data` `now` |
| `seller-vault-restore` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` `file-passcode` `label` `desktop` | `data` `now` |
| `seller-vault-switch` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `seller-vault-rotate` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `continue` `export-proposal` `leave-coins` `let-expire` `revoke` `time-check` `to` `desktop` | `data` `now` |
| `seller-payout-set` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `who` `desktop` | `data` `now` |
| `seller-payout-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `who` `desktop` | `data` `now` |
| `seller-home-stand` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `seller-terms-build` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `block` `id` `out` `registry` `desktop` | `data` `now` |
| `seller-terms-hash` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` | `data` `now` |
| `seller-history` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `who` `desktop` | `data` `now` |
| `seller-terms-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` | `data` `now` |
| `seller-offer-sign` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `company` `export-proposal` `id` `registry` `terms` `time-check` `wait` `desktop` | `data` `now` |
| `seller-link-encode` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` | `data` `now` |
| `seller-link-decode` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `link` | `data` `now` |
| `seller-receipt-paste` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `listing` `receipt` `registry` `terms` `desktop` | `data` `now` |
| `seller-watch` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-key` `buyer-payout` `candidate` `from-block` `id` `open-by` `price-feed` `registry` `scan` `terms` `desktop` | `data` `now` |
| `seller-deploy` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `id` `registry` `time-check` `desktop` | `data` `now` |
| `seller-expire` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `desktop` | `data` `now` |
| `seller-claim` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `id` `instance` `kit` `machine` `manifest-dir` `media-type` `note` `time-check` `desktop` | `data` `now` |
| `seller-refund` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `instance` `time-check` `desktop` | `data` `now` |
| `seller-settle-offer` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-bps` `case` `company` `expiry` `export-proposal` `instance` `time-check` `desktop` | `data` `now` |
| `seller-settle` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-bps` `expiry` `expiry-word` `instance` `sig-buyer` `sig-seller` `desktop` | `data` `now` |
| `seller-confirm-bysig` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `sig` `desktop` | `data` `now` |
| `seller-commit` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `note` `time-check` `desktop` | `data` `now` |
| `seller-sweep` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `token` `who` `desktop` | `data` `now` |
| `seller-dossier-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `out` `registry` `desktop` | `data` `now` |
| `seller-statement-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `out` `registry` `desktop` | `data` `now` |
| `seller-advance` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `instance` `seat` `desktop` | `data` `now` |
| `seller-redraw` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amanah` `instance` `member` `desktop` | `data` `now` |
| `seller-zikaron-status` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `home` `machine` `desktop` | `data` `now` |
| `seller-zikaron-kits` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `home` `machine` `desktop` | `data` `now` |
| `seller-product-new` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` `desktop` | `data` `now` |
| `seller-product-edit` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` `desktop` | `data` `now` |
| `seller-product-save` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` `desktop` | `data` `now` |
| `seller-product-publish` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` `desktop` | `data` `now` |
| `seller-product-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `draft` `desktop` | `data` `now` |
| `seller-product-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `desktop` | `data` `now` |
| `seller-product-live` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `desktop` | `data` `now` |
| `seller-product-link` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `guild-panel` `guild-seq` `guild-sig` `id` `judge-sig` `out` `terms` `desktop` | `data` `now` |
| `seller-product-qr` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `out` `desktop` | `data` `now` |
| `seller-product-resign` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `block` `id` `out` `registry` `wait` `desktop` | `data` `now` |
| `seller-candidate-add` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `candidate` `kind` `label` `desktop` | `data` `now` |
| `seller-candidate-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `registry` `desktop` | `data` `now` |
| `seller-candidate-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `candidate` `registry` `desktop` | `data` `now` |
| `seller-complaint-open` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `registry` `desktop` | `data` `now` |
| `seller-complaint-write` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `attach` `guild` `instance` `out` `registry` `text` `wait` `desktop` | `data` `now` |
| `seller-candidate-remove` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `candidate` `desktop` | `data` `now` |
| `seller-order-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `from` `q` `tab` `to` `units-text` `desktop` | `data` `now` |
| `seller-order-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `units-text` `desktop` | `data` `now` |
| `seller-vault-rename` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `label` `desktop` | `data` `now` |
| `seller-seat-set` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `seller-backup-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `again` `file-passcode` `out` `desktop` | `data` `now` |
| `seller-backup-restore` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` `file-passcode` `desktop` | `data` `now` |
| `seller-settings-endpoints` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `nodes` `desktop` | `data` `now` |
| `seller-settings-network` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `seller-settings-zikaron` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `zikaron-dir` `desktop` | `data` `now` |
| `seller-settings-zikaron-link` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `on` `desktop` | `data` `now` |
| `seller-settings-zone` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `zone` `desktop` | `data` `now` |
| `seller-settings-cli-path` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `on` `desktop` | `data` `now` |
| `seller-settings-proxy` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `way` `desktop` | `data` `now` |
| `seller-settings-token-add` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `decimals` `label` `token` `desktop` | `data` `now` |
| `seller-settings-token-remove` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `token` `desktop` | `data` `now` |
| `seller-settings-token-decimals` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `decimals` `token` `desktop` | `data` `now` |
| `seller-settings-company` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `company` `on` `desktop` | `data` `now` |
| `seller-settings-time-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `on` `desktop` | `data` `now` |
| `seller-settings-past-cases` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `on` `desktop` | `data` `now` |
| `seller-note-handle` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `reminder` `desktop` | `data` `now` |
| `seller-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `out` `registry` `tab` `desktop` | `data` `now` |
| `seller-seal` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `out` `registry` `desktop` | `data` `now` |
| `seller-direct-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `tx` `desktop` | `data` `now` |
| `seller-direct-give-up` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `tx` `desktop` | `data` `now` |
| `seller-payways-set` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `auto-open` `buyer-may-open` `fund` `fund-own` `open-window` `desktop` | `data` `now` |
| `seller-fund-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `company` `fund` `id` `registry` `token` `desktop` | `data` `now` |
| `seller-fund-setup` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `company` `export-proposal` `fund` `time-check` `token` `desktop` | `data` `now` |
| `seller-candidate-rename` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `candidate` `label` `desktop` | `data` `now` |
| `seller-product-listed` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `on` `desktop` | `data` `now` |
| `seller-product-post` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `registry` `desktop` | `data` `now` |
| `seller-product-revoke` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `registry` `desktop` | `data` `now` |
| `seller-product-delete` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `desktop` | `data` `now` |
| `seller-product-export-proposal` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `out` `desktop` | `data` `now` |
| `seller-pending-bump` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `registry` `desktop` | `data` `now` |
| `seller-pending-void` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `desktop` | `data` `now` |
| `seller-order-label` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `buyer` `label` `desktop` | `data` `now` |
| `seller-deliver-save` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `out` `desktop` | `data` `now` |
| `buyer-vault-init` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `key` `label` `phrase` `desktop` | `data` `now` |
| `buyer-vault-import` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `key` `label` `phrase` `desktop` | `data` `now` |
| `buyer-vault-derive` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `role` `desktop` | `data` `now` |
| `buyer-vault-lock` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `buyer-vault-unlock` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `desktop` | `data` `now` |
| `buyer-vault-passcode` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `again` `new-passcode` `desktop` | `data` `now` |
| `buyer-vault-recover` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `new-passcode` `phrase` `desktop` | `data` `now` |
| `buyer-vault-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `buyer-vault-accounts` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `desktop` | `data` `now` |
| `buyer-vault-backup` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `file-passcode` `out` `desktop` | `data` `now` |
| `buyer-vault-import-words` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `phrase` `desktop` | `data` `now` |
| `buyer-vault-new-key` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `desktop` | `data` `now` |
| `buyer-vault-phrase` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `buyer-vault-rebuild` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `again` `file` `file-passcode` `label` `new-passcode` `desktop` | `data` `now` |
| `buyer-vault-remove` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `buyer-vault-reset` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `label` `phrase` `desktop` | `data` `now` |
| `buyer-vault-restore` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` `file-passcode` `label` `desktop` | `data` `now` |
| `buyer-vault-switch` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `buyer-vault-rotate` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `continue` `export-proposal` `leave-coins` `let-expire` `revoke` `time-check` `to` `desktop` | `data` `now` |
| `buyer-payout-set` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `again` `who` `desktop` | `data` `now` |
| `buyer-payout-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `who` `desktop` | `data` `now` |
| `buyer-home-stand` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` | `data` `now` |
| `buyer-open` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `id` `link` `payout` `registry` `desktop` | `data` `now` |
| `buyer-choose` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `candidate` `link` | `data` `now` |
| `buyer-history` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `who` `desktop` | `data` `now` |
| `buyer-order-sign` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `candidate` `company` `export-proposal` `id` `link` `open-by` `out-pack` `out-receipt` `payout` `registry` `terms` `time-check` `wait` `desktop` | `data` `now` |
| `buyer-pay` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `company` `export-proposal` `id` `registry` `time-check` `to` `token` `units-text` `desktop` | `data` `now` |
| `buyer-deploy` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `id` `registry` `time-check` `desktop` | `data` `now` |
| `buyer-import` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `file` `id` `label` `pack` `tx` `desktop` | `data` `now` |
| `buyer-list` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `from` `from-block` `q` `tab` `to` `to-block` `desktop` | `data` `now` |
| `buyer-show` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `from-block` `instance` `to-block` `desktop` | `data` `now` |
| `buyer-complaint-open` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `registry` `desktop` | `data` `now` |
| `buyer-complaint-write` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `attach` `guild` `instance` `out` `registry` `text` `wait` `desktop` | `data` `now` |
| `buyer-confirm` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `instance` `time-check` `desktop` | `data` `now` |
| `buyer-cancel` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `desktop` | `data` `now` |
| `buyer-attach` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `file` `id` `link` `segment` `desktop` | `data` `now` |
| `buyer-offers` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `desktop` | `data` `now` |
| `buyer-dispute` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `advance` `amount` `amount-text` `company` `export-proposal` `instance` `pull` `time-check` `token` `desktop` | `data` `now` |
| `buyer-settle-sign` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `company` `export-proposal` `settle` `time-check` `wait` `desktop` | `data` `now` |
| `buyer-settle` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `by-call` `settle` `desktop` | `data` `now` |
| `buyer-commit` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `note` `time-check` `desktop` | `data` `now` |
| `buyer-advance` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `instance` `seat` `desktop` | `data` `now` |
| `buyer-redraw` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amanah` `instance` `member` `desktop` | `data` `now` |
| `buyer-sweep` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `token` `who` `desktop` | `data` `now` |
| `buyer-withdraw-to` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `token` `units-text` `desktop` | `data` `now` |
| `buyer-wallet-balance` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `token` `desktop` | `data` `now` |
| `buyer-wallet-send` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `token` `units-text` `desktop` | `data` `now` |
| `buyer-wallet-former-move` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `former` `token` `desktop` | `data` `now` |
| `seller-wallet-send` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `to-again` `token` `units-text` `desktop` | `data` `now` |
| `seller-wallet-former-move` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `former` `token` `desktop` | `data` `now` |
| `buyer-wallet-tx` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `tx` `desktop` | `data` `now` |
| `buyer-expire` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `desktop` | `data` `now` |
| `buyer-vault-rename` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `label` `desktop` | `data` `now` |
| `buyer-seat-set` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `buyer-backup-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `again` `file-passcode` `out` `desktop` | `data` `now` |
| `buyer-backup-restore` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `file` `file-passcode` `desktop` | `data` `now` |
| `buyer-settings-endpoints` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `nodes` `desktop` | `data` `now` |
| `buyer-settings-network` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `desktop` | `data` `now` |
| `buyer-settings-zikaron` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `zikaron-dir` `desktop` | `data` `now` |
| `buyer-settings-zikaron-link` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `on` `desktop` | `data` `now` |
| `buyer-settings-zone` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `zone` `desktop` | `data` `now` |
| `buyer-settings-cli-path` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `on` `desktop` | `data` `now` |
| `buyer-settings-proxy` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `way` `desktop` | `data` `now` |
| `buyer-settings-token-add` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `decimals` `label` `token` `desktop` | `data` `now` |
| `buyer-settings-token-remove` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `token` `desktop` | `data` `now` |
| `buyer-settings-token-decimals` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `decimals` `token` `desktop` | `data` `now` |
| `buyer-settings-company` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `company` `on` `desktop` | `data` `now` |
| `buyer-settings-time-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `on` `desktop` | `data` `now` |
| `buyer-settings-past-cases` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `on` `desktop` | `data` `now` |
| `buyer-note-handle` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `reminder` `desktop` | `data` `now` |
| `buyer-export` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `instance` `out` `registry` `tab` `desktop` | `data` `now` |
| `buyer-seal` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `out` `registry` `desktop` | `data` `now` |
| `buyer-direct-check` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `tx` `desktop` | `data` `now` |
| `buyer-direct-give-up` | `data` `now` `writer` `endpoint` `table` `roots` `proxy` `rest-keys` `chain` `logic` `passcode` `address` `tx` `desktop` | `data` `now` |

## 9 · Environment variables

Under `--proxy system` (the default) the command line follows the terminal's proxy variables (`https_proxy`,
`http_proxy`, `all_proxy`, `no_proxy`, lower or upper case; section 8, `--proxy`), as programs in a terminal do; a read
or send by the home's settings without `--proxy` (the identity's nodes, with neither `--endpoint` nor `--table`) goes
by this machine's proxy setting instead, as the desktop does (with the vault locked, the system's settings), and reads
none of them.

| Variable | Effect | Default |
|---|---|---|
| `ERAVON_TIMEOUT_SECS` | Total wall time of one HTTP/HTTPS exchange with a node, in seconds; `0` means no deadline | 30 |
| `ERAVON_TIMEOUT_MS` | The same deadline in milliseconds; when set and readable it overrides `ERAVON_TIMEOUT_SECS` | unset |
| `ERAVON_MAX_ANSWER_BYTES` | The most bytes one node answer may have; `0` means no cap | 67108864 (64 MiB) |
| `ERAVON_TRACE` | A file path: when set, diagnostic trace marks are appended there; stdout and the exit code are unchanged | unset (no trace) |
| `ERAVON_CLI_PASS` | The program key this program brings to open a sealed home with the credential (section 12); read only where a sealed home is opened, never written anywhere | unset (no key brought) |
| `LC_ALL`, `LC_MESSAGES`, `LANG`, `LANGUAGE` | The language of the line for people on stderr (section 3) | English |

For the three number variables, a value that does not parse as a whole number is ignored and the default holds
(`crates/eravon-net/src/lib.rs`, `Limits::from_env`).

## 10 · `contract`: the contract as one value

`eravon contract` takes no flags (any flag is misuse, as for every verb) and answers, exit 0, one canonical JSON
value describing this command line's own contract. The value is **generated from the closed tables in the code**,
never from a second list: the verbs and each verb's flags from `ACCEPTS` in `verbs.rs` (the table every verb's
arguments are closed by, and of which `VERBS` is the first column), the flags that stand for another from
`args::STANDS_FOR` (the table `Args::close` reads), the exit codes from `Exit::ALL` and the refusal reasons from
`Reason::ALL` in `codes.rs`. Its member names are the closed table `codes::Contract`, beside `ok`; it reads nothing
and writes nothing.

| Member | Value |
|---|---|
| `ok` | `true` |
| `exits` | array, one object per exit code in `Exit::ALL` order: `code` (the number) and `name` (`affirmed`, `denied`, `misuse`, `partial`, `unanswered`) |
| `code` | inside `exits`: the exit code, an integer |
| `name` | inside `exits`: the code's short name; inside `verbs`: the verb's name |
| `reasons` | array of the refusal reasons in `Reason::ALL` order (section 4) |
| `standsFor` | array, one object per flag that gives another flag's value another way: `flag` and `for`; a verb whose `flags` hold `for` takes `flag` too (the six secret file forms) |
| `flag` | inside `standsFor`: the flag that stands for another, without `--` |
| `for` | inside `standsFor`: the flag it stands for, without `--` |
| `verbs` | array, one object per verb in `VERBS` order: `name`, `flags` and `required` |
| `flags` | inside `verbs`: that verb's closed flag list, without `--`, in the order of its row (section 8, flags by verb); empty for a verb that takes none |
| `homeFlags` | inside `verbs`, only on a verb the desktop does through its door: the flags that verb takes beside `--desktop`, without `--`, in the order of its row in section 11 (empty for one that takes none) |
| `required` | inside `verbs`: what a call must give (`verbs::required`), in the order it is asked, each a list of the flags that give it: `data` and `now` for a verb whose row starts from a shared list (section 8), then its row's own; empty for one that must give nothing |

```
{"exits":[{"code":0,"name":"affirmed"},…],"ok":true,"reasons":["E_ARGS",…],"standsFor":[{"flag":"passcode-file","for":"passcode"},…],"verbs":[{"flags":[],"name":"contract","required":[]},{"flags":["data","now",…],"name":"seller-vault-init","required":[["data"],["now"]]},…]}
```

## 11 · `--desktop`: through the desktop

With `--desktop <the desktop's data root>`, the verbs of the table below are done by the running ERAVON desktop that holds
that data root, through its own action layer, instead of here: with its own open vault, its own hold on the data root,
its own nodes and settings, behind the same lock gate as its own keys. The command line holds no secret on this path and
writes nothing itself. Without `--desktop` every verb runs here, as it always did.

**The door.** While the desktop is unlocked and holds the data root as its writer, and the switches of section 12 open
it ("Through the desktop app" on, "With a credential" off), it keeps a door open for that data root: on macOS and Linux a local socket file in this user's machine folder (readable and writable by its owner only), on
Windows a named pipe only this user may reach and no other machine. Its place is named by the machine folder and the data
root as the system resolves them, so a data root the desktop does not hold has no door. A request finding no door
(the desktop locked or not running, not holding that data root as its writer, or "Through the desktop app" off) is
answered `E_DESKTOP` with `detail` `NOT_OPEN`, and its line names those cases and what to do: unlock the desktop, turn
that switch on in Settings, or give `--desktop` the data root the desktop holds. A data root another machine writes (its writer mark, or a
home's in it, names another machine or does not read) is one the desktop opens as a reader and keeps no door for: with
no door there the command line answers as the verb run here on it answers, `E_V_DOWN`, `downToken`
`E_STORE_OTHER_MACHINE`, exit 1, nothing written. Once connected, each side asks the
system who the other runs as and refuses another user. There is no token. Locking, letting the data root go, switching it
or quitting closes the door; a request still waiting is answered `E_DESKTOP` with `detail` `CLOSED`. The machine folder is
found as the desktop finds it: the pointer `.eravon-desk` in the folder the system keeps this app's data in, then the
default (on macOS that folder itself, elsewhere `.eravon-desk.d` in it); a folder an earlier version kept elsewhere is
not looked at.

**Order.** The arguments are read and misuse is judged exactly as without `--desktop`, before the desktop is asked (exit 2,
nothing on stdout): each verb takes `--desktop` and the flags of its row below, and nothing else (a flag the verb takes on
its own but not with `--desktop`, a secret among them, is misuse saying so); the data root must be a folder. Places are
made whole before they go (the desktop does not share this process's working folder): every flag its row below marks a
path (the flags section 8 types `path`), one that is there resolved, one that is not yet made absolute; a repeatable
flag goes with every value. Requests are done one at a time, in the order they reach the door.

**Answers.** Each verb answers as without `--desktop`: the desktop runs the same verb through the same code and sends back
its answer, which is this command line's answer, exit by it, less a key's twelve words (`phrase`): no secret crosses the
door either way, and a key rotation through the door answers without them (the desktop's identity page shows each key's
words behind the passcode). A verb that sends sends there and then, as a press of the same key on the desktop does,
while the desktop's 「命令行上链」 says so (below). Besides those:

| Reason | Exit | When |
|---|---|---|
| `E_DESKTOP` | 4 | no answer from the desktop for that data root (section 4 lists the seven `detail` words) |
| `E_ON_DESKTOP` | 1 | the verb needs a secret the desktop's open vault does not stand in for: it is done on the desktop alone |
| `E_DOOR_UNREAD` | 1 | the desktop could not read the request (its form, its size, a verb its door does not take) |
| `E_IN_FLIGHT` | 1 | the desktop is already doing what was asked; nothing new was started |
| `E_OUTCOME_LOST` | 4 | the desktop's outcome was lost before it answered; whether it was done is not told |
| `E_REKEYING` | 1 | the desktop is changing its vault's key; nothing is written or sent until it ends |
| `E_<desktop code>` | 1, 3 or 4 | any other code of the desktop's closed table, by the rule below; it exits as that name exits run directly (section 2) |
| `E_QUEUED` | 3 | the desktop's 「命令行上链」 is queue only: nothing signed or sent, the request waits on the desktop for the person (`count`: how many wait), through a lock of the same data root, until the desktop lets that data root go or quits (section 11) |
| `E_V_DOWN` | 1 | `layer` `desk`, `downToken` `E_DOOR_OTHER_CHAIN`: `--chain` names a known network other than the one the desktop is on; nothing is read or sent, the sentence points at the desktop's network setting, the seat's `settings-network` through the desktop or a run without `--desktop` and is followed by the chain asked and the desktop's (a `--chain` naming the desktop's network, or a chain no known network lives on, runs on). Not for the verbs whose `--chain` is their own argument: `settings-network` (the network to move to), `settings-endpoints` (the network the nodes are for) and `vault-rotate` (the chain of the nodes given), on both seats |

Any other refusal through the door is named by one table, every code of the desktop's closed table with its name and no
name for the rest: a code the desktop already speaks as a command line name is that name (`E_V_IO`, `E_APP_DENIED`); the
desktop locked, holding no home, or its door shut under the request is that cause's own name (`E_LOCKED`, `E_NO_HOME`,
`E_DOOR_SHUT`); a code this version does not know is `E_DESKTOP` `BROKEN`; else this command line's name of the same spelling and meaning
(`LEDGER` → `E_LEDGER`, `UNREACHABLE` → `E_UNREACHABLE`, `ALREADY_ROOTED` → `E_ALREADY_ROOTED`, `GAS_REFUSED` →
`E_GAS_REFUSED`, `GRANT_FILE` → `E_GRANT_FILE`); else the name made by one rule, `E_` before the desktop's code. This
product's verbs run through the door answer as they answer run directly, so no verb meets this table with a cause of
its own. The desktop's own code is `token` where the name is not that code, its evidence `detail`. Each exits as its name
exits run directly, by section 2's table and nothing else (`eravon_cli::deskwire::door_exit`): 4 for a network refusal,
an outcome lost and every other name the table gives 4 (`E_V_IO`, `E_STORE_IO`, `E_CHAIN_WRONG` and the rest), 3 for
`E_V_UNCONFIRMED`, 1 for the rest; `E_STORE` is never answered through the door. The names made by rule, each desktop
code and its name, in the desktop's table order:

| Desktop code | Name |
|---|---|
| `FONT_MISSING` | `E_FONT_MISSING` |
| `E_APP_FILE_MISSING` | `E_APP_FILE_MISSING` |
| `E_APP_DENIED` | `E_APP_DENIED` |
| `NOT_A_FOLDER` | `E_NOT_A_FOLDER` |
| `KEYCHAIN_MISSING` | `E_KEYCHAIN_MISSING` |
| `ENTROPY` | `E_ENTROPY` |
| `KEY_MALFORMED` | `E_KEY_MALFORMED` |
| `SIGN_FAILED` | `E_SIGN_FAILED` |
| `KEYSTORE_PARAMS` | `E_KEYSTORE_PARAMS` |
| `KEYSTORE_SHAPE` | `E_KEYSTORE_SHAPE` |
| `BAD_PASSWORD` | `E_BAD_PASSWORD` |
| `NO_HOME_DIR` | `E_NO_HOME_DIR` |
| `SETTINGS_SHAPE` | `E_SETTINGS_SHAPE` |
| `ADDRESS_SHAPE` | `E_ADDRESS_SHAPE` |
| `ADDRESS_MISMATCH` | `E_ADDRESS_MISMATCH` |
| `OCCUPIED` | `E_OCCUPIED` |
| `COPY_MISMATCH` | `E_COPY_MISMATCH` |
| `LANDING` | `E_LANDING` |
| `READ_ONLY` | `E_READ_ONLY` |
| `MIRROR_SHAPE` | `E_MIRROR_SHAPE` |
| `MIRROR_ENTRY` | `E_MIRROR_ENTRY` |
| `MIRROR_OTHER` | `E_MIRROR_OTHER` |
| `LOCKED_OUT` | `E_LOCKED_OUT` |
| `PIN_WRONG` | `E_PIN_WRONG` |
| `PIN_SHAPE` | `E_PIN_SHAPE` |
| `PIN_SET` | `E_PIN_SET` |
| `KEYBOX_MISSING` | `E_KEYBOX_MISSING` |
| `KEYBOX_SHAPE` | `E_KEYBOX_SHAPE` |
| `KEYBOX_SLOT` | `E_KEYBOX_SLOT` |
| `KEYBOX_NOT_EMPTY` | `E_KEYBOX_NOT_EMPTY` |
| `KEYBOX_LOCKED` | `E_KEYBOX_LOCKED` |
| `KDF_BELOW_FLOOR` | `E_KDF_BELOW_FLOOR` |
| `MACHINE_SHAPE` | `E_MACHINE_SHAPE` |
| `INSUFFICIENT_FUNDS` | `E_INSUFFICIENT_FUNDS` |
| `NONCE_USED` | `E_NONCE_USED` |
| `ALREADY_PENDING` | `E_ALREADY_PENDING` |
| `UNDERPRICED` | `E_UNDERPRICED` |
| `GAS_TOO_LOW` | `E_GAS_TOO_LOW` |
| `CONTRACT_REFUSED` | `E_CONTRACT_REFUSED` |
| `RATE_LIMITED` | `E_RATE_LIMITED` |
| `METHOD_MISSING` | `E_METHOD_MISSING` |
| `NODE_AUTH` | `E_NODE_AUTH` |
| `SERVICE_UNSERVED` | `E_SERVICE_UNSERVED` |
| `SERVICE_KEY_MISSING` | `E_SERVICE_KEY_MISSING` |
| `WRONG_CHAIN` | `E_WRONG_CHAIN` |
| `NODE_REFUSED` | `E_NODE_REFUSED` |
| `NODE_TLS` | `E_NODE_TLS` |
| `PROXY_UNREACHABLE` | `E_PROXY_UNREACHABLE` |
| `PROXY_CREDENTIALS_MISSING` | `E_PROXY_CREDENTIALS_MISSING` |
| `PROXY_CREDENTIALS_REFUSED` | `E_PROXY_CREDENTIALS_REFUSED` |
| `NODE_TIMEOUT` | `E_NODE_TIMEOUT` |
| `ANSWER_TOO_LONG` | `E_ANSWER_TOO_LONG` |
| `ANSWER_NOT_JSON` | `E_ANSWER_NOT_JSON` |
| `SEAT_UNSEATED` | `E_SEAT_UNSEATED` |
| `SEAT_DOMAIN` | `E_SEAT_DOMAIN` |
| `BACKUP_NOT_LANDED` | `E_BACKUP_NOT_LANDED` |
| `RECOVERY_NO_MATCH` | `E_RECOVERY_NO_MATCH` |
| `PATH_RELATIVE` | `E_PATH_RELATIVE` |
| `NO_ENDPOINT` | `E_NO_ENDPOINT` |
| `DISAGREE` | `E_DISAGREE` |
| `CHAIN_SHAPE` | `E_CHAIN_SHAPE` |
| `LEDGER_NOT_FETCHED` | `E_LEDGER_NOT_FETCHED` |
| `NEWER_ELSEWHERE` | `E_NEWER_ELSEWHERE` |
| `ENTRY_REFUSED` | `E_ENTRY_REFUSED` |
| `NO_GENESIS` | `E_NO_GENESIS` |
| `FORKED_ROOT` | `E_FORKED_ROOT` |
| `AUDIT_INPUT` | `E_AUDIT_INPUT` |
| `NOT_ADOPTABLE` | `E_NOT_ADOPTABLE` |
| `RESTORE_PARTIAL` | `E_RESTORE_PARTIAL` |
| `CANNOT_LAY` | `E_CANNOT_LAY` |
| `NOT_A_HOME` | `E_NOT_A_HOME` |
| `KEY_NOT_STORED` | `E_KEY_NOT_STORED` |
| `GIT_SHAPE` | `E_GIT_SHAPE` |
| `NOT_A_REPO` | `E_NOT_A_REPO` |
| `REF_MISSING` | `E_REF_MISSING` |
| `OBJECT_MISSING` | `E_OBJECT_MISSING` |
| `BROKEN` | `E_BROKEN` |
| `CONTENT_SHAPE` | `E_CONTENT_SHAPE` |
| `QUEUE_SHAPE` | `E_QUEUE_SHAPE` |
| `QUEUE_EMPTY` | `E_QUEUE_EMPTY` |
| `NO_REGISTRY` | `E_NO_REGISTRY` |
| `NO_CHAIN_ID` | `E_NO_CHAIN_ID` |
| `GAS_NOT_ESTIMATED` | `E_GAS_NOT_ESTIMATED` |
| `SEND_FAILED` | `E_SEND_FAILED` |
| `NOT_AUDITED` | `E_NOT_AUDITED` |
| `SUBJECT_MISSING` | `E_SUBJECT_MISSING` |
| `DIR_EMPTY` | `E_DIR_EMPTY` |
| `SCAN_REFUSED` | `E_SCAN_REFUSED` |
| `FIELD_MISSING` | `E_FIELD_MISSING` |
| `KIT_REFUSED` | `E_KIT_REFUSED` |
| `CONFLICT` | `E_CONFLICT` |
| `HANDED_OVER` | `E_HANDED_OVER` |
| `NO_BYTES` | `E_NO_BYTES` |
| `WORKER_PANICKED` | `E_WORKER_PANICKED` |
| `NOT_HIS_BOOK` | `E_NOT_HIS_BOOK` |
| `NOT_THIS_LEDGER` | `E_NOT_THIS_LEDGER` |
| `ONLY_GRANTS_HELD` | `E_ONLY_GRANTS_HELD` |
| `ALREADY_HELD` | `E_ALREADY_HELD` |
| `GRANT_NOT_HELD` | `E_GRANT_NOT_HELD` |
| `GRANT_DIR_EMPTY` | `E_GRANT_DIR_EMPTY` |
| `ALREADY_ANCHORED` | `E_ALREADY_ANCHORED` |
| `PAYLOAD_REFUSED` | `E_PAYLOAD_REFUSED` |
| `CHAIN_UNREACHED` | `E_CHAIN_UNREACHED` |
| `IDENTITY_EXISTS` | `E_IDENTITY_EXISTS` |
| `IDENTITY_HERE_AS` | `E_IDENTITY_HERE_AS` |
| `IDENTITY_NAME_TAKEN` | `E_IDENTITY_NAME_TAKEN` |
| `PLACE_ONE_LINE` | `E_PLACE_ONE_LINE` |
| `NO_IDENTITY` | `E_NO_IDENTITY` |
| `PHRASE_WORDS` | `E_PHRASE_WORDS` |
| `PHRASE_INVALID` | `E_PHRASE_INVALID` |
| `PHRASE_CONFIRM` | `E_PHRASE_CONFIRM` |
| `NO_WORDS` | `E_NO_WORDS` |
| `DELETE_UNBACKED` | `E_DELETE_UNBACKED` |
| `PASSWORDS_DIFFER` | `E_PASSWORDS_DIFFER` |
| `PASSWORD_SHORT` | `E_PASSWORD_SHORT` |
| `PASSWORD_LONG` | `E_PASSWORD_LONG` |
| `IDENTITIES_SHAPE` | `E_IDENTITIES_SHAPE` |
| `PUBLISH_NO_KIT` | `E_PUBLISH_NO_KIT` |
| `TERMS_MISMATCH` | `E_TERMS_MISMATCH` |
| `GRANT_FILE_KIT` | `E_GRANT_FILE_KIT` |
| `REMOTE_KIT` | `E_REMOTE_KIT` |
| `REMOTE_STATUS` | `E_REMOTE_STATUS` |
| `REMOTE_REDIRECT` | `E_REMOTE_REDIRECT` |
| `REMOTE_TOO_LARGE` | `E_REMOTE_TOO_LARGE` |
| `REMOTE_TIMEOUT` | `E_REMOTE_TIMEOUT` |
| `REMOTE_UNREACHABLE` | `E_REMOTE_UNREACHABLE` |
| `REMOTE_CERT` | `E_REMOTE_CERT` |
| `REMOTE_NOT_HTTPS` | `E_REMOTE_NOT_HTTPS` |
| `NOT_AN_ORIGINAL` | `E_NOT_AN_ORIGINAL` |
| `E_APP_TRACE_FULL` | `E_APP_TRACE_FULL` |
| `LOCAL_SEAL` | `E_LOCAL_SEAL` |
| `RECOVERY_NOT_PRIMARY` | `E_RECOVERY_NOT_PRIMARY` |
| `PRIMARY_DELETE` | `E_PRIMARY_DELETE` |
| `PRIMARY_NO_KEYFILE` | `E_PRIMARY_NO_KEYFILE` |
| `PRIMARY_ALREADY` | `E_PRIMARY_ALREADY` |
| `BACKUP_PASSWORD` | `E_BACKUP_PASSWORD` |
| `BACKUP_NOT_OURS` | `E_BACKUP_NOT_OURS` |
| `BACKUP_TOO_NEW` | `E_BACKUP_TOO_NEW` |
| `BACKUP_SHAPE` | `E_BACKUP_SHAPE` |
| `BACKUP_NO_IDENTITY` | `E_BACKUP_NO_IDENTITY` |
| `HOME_UNREACHABLE` | `E_HOME_UNREACHABLE` |
| `BUSY_FOR_REKEY` | `E_BUSY_FOR_REKEY` |
| `DIALOG_UNAVAILABLE` | `E_DIALOG_UNAVAILABLE` |
| `LOCAL_SET_ASIDE` | `E_LOCAL_SET_ASIDE` |
| `ENTRIES_UNREADABLE` | `E_ENTRIES_UNREADABLE` |
| `NETWORK_LISTED` | `E_NETWORK_LISTED` |
| `INSIDE_HOME` | `E_INSIDE_HOME` |
| `E_CLI_PATH_TAKEN` | `E_CLI_PATH_TAKEN` |
| `E_CLI_PATH_CANCELLED` | `E_CLI_PATH_CANCELLED` |
| `E_CLI_PATH_NOT_ALLOWED` | `E_CLI_PATH_NOT_ALLOWED` |
| `E_CLI_PATH_UNSUPPORTED` | `E_CLI_PATH_UNSUPPORTED` |
| `BATCH_VOIDED` | `E_BATCH_VOIDED` |
| `CREDENTIAL_EXPIRED` | `E_CREDENTIAL_EXPIRED` |
| `CREDENTIAL_MISSING` | `E_CREDENTIAL_MISSING` |
| `CREDENTIAL_SHAPE` | `E_CREDENTIAL_SHAPE` |
| `MACHINE_HELD` | `E_MACHINE_HELD` |
| `CLI_ALONE_ON` | `E_CLI_ALONE_ON` |
| `E_APP_CLI_ANCHOR_GREY` | `E_APP_CLI_ANCHOR_GREY` |
| `CLI_ALONE_DROPPED` | `E_CLI_ALONE_DROPPED` |
| `E_CANDS_LABEL` | `E_CANDS_LABEL` |
| `E_CANDS_ADDRESS` | `E_CANDS_ADDRESS` |
| `E_CANDS_POINTER` | `E_CANDS_POINTER` |
| `E_CANDS_CHAIN` | `E_CANDS_CHAIN` |
| `E_CANDS_EXISTS` | `E_CANDS_EXISTS` |
| `E_CANDS_MISSING` | `E_CANDS_MISSING` |
| `E_CANDS_KIND` | `E_CANDS_KIND` |
| `E_CHAIN_TRANSPORT` | `E_CHAIN_TRANSPORT` |
| `E_CHAIN_ENDPOINT` | `E_CHAIN_ENDPOINT` |
| `E_CHAIN_EXECUTION` | `E_CHAIN_EXECUTION` |
| `E_CHAIN_DISAGREE` | `E_CHAIN_DISAGREE` |
| `E_CHAIN_WRONG` | `E_CHAIN_WRONG` |
| `E_CHAIN_USAGE` | `E_CHAIN_USAGE` |
| `E_CHAIN_UNREAD` | `E_CHAIN_UNREAD` |
| `E_CHAIN_ECHO` | `E_CHAIN_ECHO` |
| `E_V_ON_DESKTOP` | `E_V_ON_DESKTOP` |
| `E_V_DESKTOP` | `E_V_DESKTOP` |
| `E_PAYWAYS_CHANNEL` | `E_PAYWAYS_CHANNEL` |
| `E_PAYWAYS_ID_FORM` | `E_PAYWAYS_ID_FORM` |
| `E_PAYWAYS_MIRROR_SCHEME` | `E_PAYWAYS_MIRROR_SCHEME` |
| `E_PAYWAYS_MIRROR_FORM` | `E_PAYWAYS_MIRROR_FORM` |
| `E_PAYWAYS_MIRROR_DUP` | `E_PAYWAYS_MIRROR_DUP` |
| `E_PAYWAYS_TEST_EMPTY` | `E_PAYWAYS_TEST_EMPTY` |
| `E_PAYWAYS_PAYLOAD` | `E_PAYWAYS_PAYLOAD` |
| `E_PAYWAYS_RETURN` | `E_PAYWAYS_RETURN` |
| `E_R1_DOSSIER` | `E_R1_DOSSIER` |
| `E_R1_FORM` | `E_R1_FORM` |
| `E_A3_FORM` | `E_A3_FORM` |
| `E_A3_REBUILD` | `E_A3_REBUILD` |
| `E_A1_FORM` | `E_A1_FORM` |
| `E_A1_ABI` | `E_A1_ABI` |
| `E_A1_CODEHASH` | `E_A1_CODEHASH` |
| `E_A1_PRECHECK` | `E_A1_PRECHECK` |
| `E_STORE_ROOT` | `E_STORE_ROOT` |
| `E_STORE_NAME` | `E_STORE_NAME` |
| `E_STORE_KIND` | `E_STORE_KIND` |
| `E_STORE_VERSION` | `E_STORE_VERSION` |
| `E_STORE_FORM` | `E_STORE_FORM` |
| `E_STORE_MISSING` | `E_STORE_MISSING` |
| `E_STORE_EXISTS` | `E_STORE_EXISTS` |
| `E_STORE_IO` | `E_STORE_IO` |
| `E_STORE_LOCKED` | `E_STORE_LOCKED` |
| `E_STORE_ARCHIVE` | `E_STORE_ARCHIVE` |
| `E_STORE_MIRROR` | `E_STORE_MIRROR` |
| `E_STORE_TIME` | `E_STORE_TIME` |
| `E_STORE_CAP` | `E_STORE_CAP` |
| `E_STORE_NO_KEY` | `E_STORE_NO_KEY` |
| `E_STORE_SEALED` | `E_STORE_SEALED` |
| `E_STORE_UNREAD` | `E_STORE_UNREAD` |
| `E_STORE_STALE` | `E_STORE_STALE` |
| `E_STORE_OTHER_MACHINE` | `E_STORE_OTHER_MACHINE` |
| `E_STORE_MACHINE` | `E_STORE_MACHINE` |
| `E_VAULT_RULE` | `E_VAULT_RULE` |
| `E_VAULT_PASSCODE` | `E_VAULT_PASSCODE` |
| `E_VAULT_DEAD` | `E_VAULT_DEAD` |
| `E_VAULT_LOCKED` | `E_VAULT_LOCKED` |
| `E_VAULT_MNEMONIC` | `E_VAULT_MNEMONIC` |
| `E_VAULT_SEALED` | `E_VAULT_SEALED` |
| `E_VAULT_FORM` | `E_VAULT_FORM` |
| `E_VAULT_KDF_BOUND` | `E_VAULT_KDF_BOUND` |
| `E_VAULT_PATH` | `E_VAULT_PATH` |
| `E_VAULT_IO` | `E_VAULT_IO` |
| `E_VAULT_KEYFILE_BROKEN` | `E_VAULT_KEYFILE_BROKEN` |
| `E_VAULT_EXISTS` | `E_VAULT_EXISTS` |
| `E_VAULT_NO_IDENTITY` | `E_VAULT_NO_IDENTITY` |
| `E_VAULT_MIGRATE` | `E_VAULT_MIGRATE` |
| `E_VAULT_ADDRESS` | `E_VAULT_ADDRESS` |
| `E_VAULT_NOT_BACKUP` | `E_VAULT_NOT_BACKUP` |
| `E_VAULT_BACKUP_PASSWORD` | `E_VAULT_BACKUP_PASSWORD` |
| `E_VAULT_BACKUP_VERSION` | `E_VAULT_BACKUP_VERSION` |
| `E_VAULT_KEYSTORE_PARAMS` | `E_VAULT_KEYSTORE_PARAMS` |
| `E_VAULT_HEAD_UNREAD` | `E_VAULT_HEAD_UNREAD` |
| `E_VAULT_NAME_KEY` | `E_VAULT_NAME_KEY` |
| `E_VAULT_PASSWORD_LONG` | `E_VAULT_PASSWORD_LONG` |
| `E_VAULT_BACKUP_NOT_LANDED` | `E_VAULT_BACKUP_NOT_LANDED` |
| `E_VAULT_KDF_FLOOR` | `E_VAULT_KDF_FLOOR` |
| `E_VAULT_BACKUP_SHAPE` | `E_VAULT_BACKUP_SHAPE` |
| `E_ZK_INDEX_FORM` | `E_ZK_INDEX_FORM` |
| `E_ZK_INDEX_SHAPE` | `E_ZK_INDEX_SHAPE` |
| `E_ZK_NO_SUCH_KIT` | `E_ZK_NO_SUCH_KIT` |
| `E_ZK_PACK` | `E_ZK_PACK` |
| `E_ZK_IO` | `E_ZK_IO` |
| `E_ZK_ARG` | `E_ZK_ARG` |
| `E_P6_BY_CALL_KEY` | `E_P6_BY_CALL_KEY` |
| `E_P6_FORM` | `E_P6_FORM` |
| `E_P6_NOTHING` | `E_P6_NOTHING` |
| `E_P6_NOT_COMPANY` | `E_P6_NOT_COMPANY` |
| `E_P6_NOT_OPEN` | `E_P6_NOT_OPEN` |
| `E_P6_NO_PACK` | `E_P6_NO_PACK` |
| `E_P6_NO_PAYOUT` | `E_P6_NO_PAYOUT` |
| `E_P6_NO_TERMS` | `E_P6_NO_TERMS` |
| `E_P6_OPENED` | `E_P6_OPENED` |
| `E_P6_PULL_KEY` | `E_P6_PULL_KEY` |
| `E_P6_READONLY` | `E_P6_READONLY` |
| `E_P6_SETTLE_EXPIRED` | `E_P6_SETTLE_EXPIRED` |
| `E_P6_SETTLE_FORM` | `E_P6_SETTLE_FORM` |
| `E_P6_SETTLE_GATE` | `E_P6_SETTLE_GATE` |
| `E_P6_SHORT` | `E_P6_SHORT` |
| `E_P6_STALE` | `E_P6_STALE` |
| `E_P4_NOT_OPENED` | `E_P4_NOT_OPENED` |
| `E_P4_FOREIGN_KEY` | `E_P4_FOREIGN_KEY` |
| `E_P4_NO_ENDPOINT` | `E_P4_NO_ENDPOINT` |
| `E_P4_UNTRACED` | `E_P4_UNTRACED` |
| `E_P3_OPEN_BY_PINNED` | `E_P3_OPEN_BY_PINNED` |
| `E_P3_COMPANY_TAKEN` | `E_P3_COMPANY_TAKEN` |
| `E_P3_NO_ENDPOINT` | `E_P3_NO_ENDPOINT` |
| `E_P3_STANDARD_CHAIN` | `E_P3_STANDARD_CHAIN` |
| `E_P3_STANDARD_LOGIC` | `E_P3_STANDARD_LOGIC` |
| `E_P3_STANDARD_NO_CODE` | `E_P3_STANDARD_NO_CODE` |
| `E_P7_AMOUNT` | `E_P7_AMOUNT` |
| `E_P7_DECIMALS` | `E_P7_DECIMALS` |
| `E_P7_KEEP` | `E_P7_KEEP` |
| `E_P7_OVER` | `E_P7_OVER` |
| `E_P7_RECEIPT` | `E_P7_RECEIPT` |
| `E_P7_STALE` | `E_P7_STALE` |
| `E_POOL_NO_GUILD_TERMS` | `E_POOL_NO_GUILD_TERMS` |
| `E_POOL_NO_PANEL` | `E_POOL_NO_PANEL` |
| `E_POOL_TERMS_DIGEST` | `E_POOL_TERMS_DIGEST` |
| `E_CANDS_NO_REGISTRY` | `E_CANDS_NO_REGISTRY` |
| `E_CANDS_UNREACHABLE` | `E_CANDS_UNREACHABLE` |
| `E_CANDS_NO_DOCUMENT` | `E_CANDS_NO_DOCUMENT` |
| `E_CANDS_UNVERIFIED` | `E_CANDS_UNVERIFIED` |
| `E_CANDS_RETIRED` | `E_CANDS_RETIRED` |
| `E_VAULT_PARTY_KEY` | `E_VAULT_PARTY_KEY` |
| `E_ZK_NOT_CONNECTED` | `E_ZK_NOT_CONNECTED` |
| `E_ZK_POINTER_STALE` | `E_ZK_POINTER_STALE` |
| `E_ZK_NO_KITS` | `E_ZK_NO_KITS` |
| `READS_UNKEPT` | `E_READS_UNKEPT` |
| `CREDENTIAL_PASS_MISSING` | `E_CREDENTIAL_PASS_MISSING` |
| `CREDENTIAL_PASS_UNKNOWN` | `E_CREDENTIAL_PASS_UNKNOWN` |
| `CREDENTIAL_NOTE` | `E_CREDENTIAL_NOTE` |
| `CREDENTIAL_FULL` | `E_CREDENTIAL_FULL` |
| `CREDENTIAL_ROW_GONE` | `E_CREDENTIAL_ROW_GONE` |
| `CREDENTIAL_RECLAIMED` | `E_CREDENTIAL_RECLAIMED` |
| `LOCKED` | `E_LOCKED` |
| `NO_HOME` | `E_NO_HOME` |
| `DOOR_SHUT` | `E_DOOR_SHUT` |
| `unknown` | `E_UNKNOWN` |

**Signing through the door.** A request that signs with the seat's key or sends from it (a verb with `send` among its
flags asked with `--send true`, the key rotation among them, and the verbs that sign whether or not they send:
`seller-offer-sign`, `seller-product-publish`, `seller-product-resign`, `seller-settle-offer`, `buyer-order-sign`,
`buyer-confirm`, `buyer-dispute`, `buyer-settle-sign` and each seat's `complaint-write`; `buyer-settle` too, which signs its countersignature into the call it forms unless `--by-call true`) goes where the desktop's own cell 「命令行上链」 says
(settings › command line; machine-wide, changed on the desktop only: no verb and no flag of the command line or the door
changes it). The cell is in force only while the command line writes through the desktop (「经桌面 App 操作」 on, 「经凭据
操作」 off); otherwise the window greys it out (the stored choice kept, in force again once the desktop way is back), the
drive door's `set-cli-anchor` is refused `E_APP_CLI_ANCHOR_GREY`, and every road sends as 「自动发送」. A request that only
reads, scans or forms its calls runs at once either way.

- **Send automatically** (the default, also when the cell was never set): it runs at once, as a press of the same key on
  the desktop does.
- **Queue only**: it does not run. It waits on the desktop, which shows the person a card naming the verb and the flags
  it came with, and runs it only once they approve it there; declined, nothing is signed or sent. Its answer: with
  `--wait <seconds>` (more than zero; every verb that can wait on the card takes it, the verbs that only sign among them) the answer is kept open until the person acts on it (approved, the verb's own
  answer; declined, `E_APP_DENIED`, exit 1) or until those seconds pass (then `E_QUEUED`,
  exit 3, the request still waiting; once approved, its seconds no longer run out and it keeps the answer open until it
  runs); without it `E_QUEUED` at once (exit 3). While an answer is kept open the door takes no further request. A
  request whose answer is kept open when the desktop locks, lets the data root go or switches it, approved or not, is
  answered `E_DESKTOP` with `detail` `CLOSED` and let go; nothing of it runs. One already answered `E_QUEUED` stays
  through a lock and waits again once the same data root is unlocked (approved, it runs then); the desktop letting that
  data root go or switching to another drops it (the desktop says how many), and quitting the desktop loses it. The card
  is shown, and approved or declined, on an unlocked desktop only. Approved while another request of the door is in
  flight, it runs once that one lands. Approved after its `E_QUEUED`, the desktop says how its own run went, a lock
  while it ran included; one the lock stopped before it ran stays approved and runs once the desktop unlocks.

**The verbs and the flags each takes beside `--desktop`.** Every verb of the two seats that opens the vault (it reads
sealed data, signs, writes the data root or sends) is a row here, its flags its own less the data root, the passcode, the
REST keys file and every secret, the shared ones first: one judgement for this table, the seats' verbs and the MCP tools
(`schema::door_row`). The eleven verbs that answer from a locked data root, a file given or the chain do not take
`--desktop` (it is misuse with them): `seller-vault-lock`, `seller-vault-list`, `seller-home-stand`,
`seller-terms-hash`, `seller-terms-check`, `seller-link-encode`, `seller-link-decode`, `buyer-vault-lock`,
`buyer-vault-list`, `buyer-home-stand` and `buyer-choose`. `mcp`'s tools through the desktop take this way (section 13).

| Verb | Flags beside `--desktop` |
|---|---|
| `seller-vault-init` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `label` |
| `seller-vault-import` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `seller-vault-derive` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `role` |
| `seller-vault-unlock` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `seller-vault-passcode` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `seller-vault-recover` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-vault-accounts` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `seller-vault-backup` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `out` |
| `seller-vault-import-words` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `seller-vault-new-key` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `seller-vault-phrase` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-vault-rebuild` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` `label` |
| `seller-vault-remove` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-vault-reset` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `seller-vault-restore` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` `label` |
| `seller-vault-switch` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-vault-rotate` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `continue` `export-proposal` `leave-coins` `let-expire` `revoke` `time-check` `to` |
| `seller-payout-set` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `who` |
| `seller-payout-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `who` |
| `seller-terms-build` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `block` `id` `out` `registry` |
| `seller-history` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `who` |
| `seller-offer-sign` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `company` `export-proposal` `id` `registry` `terms` `time-check` `wait` |
| `seller-receipt-paste` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` `listing` `receipt` `registry` `terms` |
| `seller-watch` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-key` `buyer-payout` `candidate` `from-block` `id` `open-by` `price-feed` `registry` `scan` `terms` |
| `seller-deploy` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `id` `registry` `time-check` |
| `seller-expire` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` |
| `seller-claim` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `id` `instance` `kit` `machine` `manifest-dir` `media-type` `note` `time-check` |
| `seller-refund` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `instance` `time-check` |
| `seller-settle-offer` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-bps` `case` `company` `expiry` `export-proposal` `instance` `time-check` |
| `seller-settle` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `buyer-bps` `expiry` `expiry-word` `instance` `sig-buyer` `sig-seller` |
| `seller-confirm-bysig` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `sig` |
| `seller-commit` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `note` `time-check` |
| `seller-sweep` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `token` `who` |
| `seller-dossier-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `out` `registry` |
| `seller-statement-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `out` `registry` |
| `seller-advance` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `instance` `seat` |
| `seller-redraw` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amanah` `instance` `member` |
| `seller-zikaron-status` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `home` `machine` |
| `seller-zikaron-kits` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `home` `machine` |
| `seller-product-new` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` |
| `seller-product-edit` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` |
| `seller-product-save` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` |
| `seller-product-publish` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `draft-file` `id` `note` `price` `registry` `series-id` `stage` `stages` `t1` `t1h` `t1m` `t2` `t2h` `t2m` `title` |
| `seller-product-list` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `draft` |
| `seller-product-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` |
| `seller-product-live` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` |
| `seller-product-link` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `guild-panel` `guild-seq` `guild-sig` `id` `judge-sig` `out` `terms` |
| `seller-product-qr` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` `out` |
| `seller-product-resign` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `block` `id` `out` `registry` `wait` |
| `seller-candidate-add` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `candidate` `kind` `label` |
| `seller-candidate-list` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `registry` |
| `seller-candidate-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `candidate` `registry` |
| `seller-complaint-open` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `registry` |
| `seller-complaint-write` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `attach` `guild` `instance` `out` `registry` `text` `wait` |
| `seller-candidate-remove` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `candidate` |
| `seller-order-list` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `from` `q` `tab` `to` `units-text` |
| `seller-order-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `units-text` |
| `seller-vault-rename` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `label` |
| `seller-seat-set` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-backup-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `out` |
| `seller-backup-restore` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` |
| `seller-settings-endpoints` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `nodes` |
| `seller-settings-network` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `seller-settings-zikaron` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `zikaron-dir` |
| `seller-settings-zikaron-link` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `on` |
| `seller-settings-zone` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `zone` |
| `seller-settings-cli-path` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `on` |
| `seller-settings-proxy` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `way` |
| `seller-settings-token-add` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `decimals` `label` `token` |
| `seller-settings-token-remove` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `token` |
| `seller-settings-token-decimals` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `decimals` `token` |
| `seller-settings-company` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `company` `on` |
| `seller-settings-time-check` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `on` |
| `seller-settings-past-cases` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `on` |
| `seller-note-handle` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `reminder` |
| `seller-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `out` `registry` `tab` |
| `seller-seal` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `out` `registry` |
| `seller-direct-check` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `tx` |
| `seller-direct-give-up` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `tx` |
| `seller-payways-set` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `auto-open` `buyer-may-open` `fund` `fund-own` `open-window` |
| `seller-fund-check` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `company` `fund` `id` `registry` `token` |
| `seller-fund-setup` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `company` `export-proposal` `fund` `time-check` `token` |
| `seller-candidate-rename` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `candidate` `label` |
| `seller-product-listed` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` `on` |
| `seller-product-post` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `registry` |
| `seller-product-revoke` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` `registry` |
| `seller-product-delete` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` |
| `seller-product-export-proposal` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` `out` |
| `seller-pending-bump` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `registry` |
| `seller-pending-void` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` |
| `seller-order-label` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `buyer` `label` |
| `seller-deliver-save` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `out` |
| `buyer-vault-init` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `label` |
| `buyer-vault-import` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `label` |
| `buyer-vault-derive` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `role` |
| `buyer-vault-unlock` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `buyer-vault-passcode` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `buyer-vault-recover` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-vault-accounts` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` |
| `buyer-vault-backup` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `out` |
| `buyer-vault-import-words` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `buyer-vault-new-key` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `buyer-vault-phrase` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-vault-rebuild` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` `label` |
| `buyer-vault-remove` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-vault-reset` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `label` |
| `buyer-vault-restore` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` `label` |
| `buyer-vault-switch` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-vault-rotate` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `continue` `export-proposal` `leave-coins` `let-expire` `revoke` `time-check` `to` |
| `buyer-payout-set` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `who` |
| `buyer-payout-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `who` |
| `buyer-open` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `id` `link` `payout` `registry` |
| `buyer-history` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `who` |
| `buyer-order-sign` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `candidate` `company` `export-proposal` `id` `link` `open-by` `out-pack` `out-receipt` `payout` `registry` `terms` `time-check` `wait` |
| `buyer-pay` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `company` `export-proposal` `id` `registry` `time-check` `to` `token` `units-text` |
| `buyer-deploy` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `id` `registry` `time-check` |
| `buyer-import` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `file` `id` `label` `pack` `tx` |
| `buyer-list` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `from` `from-block` `q` `tab` `to` `to-block` |
| `buyer-show` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `from-block` `instance` `to-block` |
| `buyer-complaint-open` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `registry` |
| `buyer-complaint-write` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `attach` `guild` `instance` `out` `registry` `text` `wait` |
| `buyer-confirm` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `company` `export-proposal` `instance` `time-check` |
| `buyer-cancel` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` |
| `buyer-attach` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `file` `id` `link` `segment` |
| `buyer-offers` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` |
| `buyer-dispute` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `advance` `amount` `amount-text` `company` `export-proposal` `instance` `pull` `time-check` `token` |
| `buyer-settle-sign` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `company` `export-proposal` `settle` `time-check` `wait` |
| `buyer-settle` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `by-call` `settle` |
| `buyer-commit` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `company` `export-proposal` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `note` `time-check` |
| `buyer-advance` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `case` `instance` `seat` |
| `buyer-redraw` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amanah` `instance` `member` |
| `buyer-sweep` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `instance` `token` `who` |
| `buyer-withdraw-to` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `token` `units-text` |
| `buyer-wallet-balance` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `token` |
| `buyer-wallet-send` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `token` `units-text` |
| `buyer-wallet-former-move` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `former` `token` |
| `seller-wallet-send` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `amount` `amount-text` `to` `to-again` `token` `units-text` |
| `seller-wallet-former-move` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `former` `token` |
| `buyer-wallet-tx` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `tx` |
| `buyer-expire` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `send` `wait` `gas-limit` `max-fee` `priority-fee` `address` `id` |
| `buyer-vault-rename` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `label` |
| `buyer-seat-set` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-backup-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `out` |
| `buyer-backup-restore` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `file` |
| `buyer-settings-endpoints` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `nodes` |
| `buyer-settings-network` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` |
| `buyer-settings-zikaron` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `zikaron-dir` |
| `buyer-settings-zikaron-link` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `on` |
| `buyer-settings-zone` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `zone` |
| `buyer-settings-cli-path` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `on` |
| `buyer-settings-proxy` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `way` |
| `buyer-settings-token-add` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `decimals` `label` `token` |
| `buyer-settings-token-remove` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `token` |
| `buyer-settings-token-decimals` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `decimals` `token` |
| `buyer-settings-company` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `company` `on` |
| `buyer-settings-time-check` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `on` |
| `buyer-settings-past-cases` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `on` |
| `buyer-note-handle` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `reminder` |
| `buyer-export` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `instance` `out` `registry` `tab` |
| `buyer-seal` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `home` `instance` `kit` `machine` `manifest` `manifest-dir` `manifest-file` `out` `registry` |
| `buyer-direct-check` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `tx` |
| `buyer-direct-give-up` | `now` `writer` `endpoint` `table` `roots` `proxy` `chain` `logic` `address` `tx` |

## 12 · With a credential: the switches and the credential

**Two switches** in the desktop (Settings > Command line and AI control, the group "Automation level") decide how the
command line may write the data the desktop keeps sealed. The higher outranks the lower, so there is one way at any time:

| With a credential | Through the desktop app | How the command line writes | The door (section 11) |
|---|---|---|---|
| off | off | with `--passcode` only | closed |
| off | on | through the door, while the desktop is unlocked | open while unlocked |
| on | on or off (greyed, cannot be switched) | alone, with the credential, while the desktop is not open on the data root | closed |

`mcp`'s write tools follow the same switches (section 13): with the credential while it is in this machine's folder,
through the door otherwise; it adds no way and no switch of its own.

**The credential.** Turning "With a credential" on asks for the passcode and a validity (minutes, hours or days, or
never expiring). The desktop then writes a credential file in this user's machine folder, readable and writable by its
owner only: when it was issued, when it expires, and one row per program key, and nothing else. It holds no program
key yet: each program the command line writes for brings a key of its own. "Add a program key" (past the passcode,
with a one-line note of at most 40 characters, at most 16 keys) adds a row: the master key sealed under that program
key, the note and when it was added; the key itself, `evp_` and 64 hex digits, is shown once on the desktop and kept
nowhere. A program gives its key in the environment variable `ERAVON_CLI_PASS` (section 9); the command line opens
the row it opens and takes the master key from it: no passcode. Deleting a row makes its key worthless at once and
leaves the others. The expiry is checked at every use against the verb's `--now`. Turning the switch off removes the
file at once; an expired one is removed when it is met; a new master key on the desktop removes it with every row, and
the switch goes off. A file an earlier version wrote (one key for every program) is not taken: the desktop removes it
when it unlocks, turns the switch off and says so once; the command line answers it `E_CREDENTIAL_SHAPE` and removes
it. Turn the switch on again and add program keys. A changed passcode keeps the credential working. A credential that fails counts no passcode try.

**What is written.** While the credential is in this machine's folder, a seller or buyer verb given no `--passcode`
opens the vault with it (`eravon_cli::sealed`) and runs on its `--data` as with the passcode; `--passcode` given is
taken as it always was. Writing takes the data root's writer lock for that verb (section 8, `--writer`): a data root
another writer holds at that moment is refused, nothing written; the desktop open on it holds it, and a write through
the credential is then answered `E_V_DOWN`, `layer` `desk`, `downToken` `E_CREDENTIAL_DESKTOP_HOLDS`, exit 1, naming the
way (quit the desktop, or turn the credential off and write through it with `--desktop`). The credential's refusals
are answered by their own names (section 11's table), exit 1: `E_CREDENTIAL_EXPIRED` (its time is up; it was
removed), `E_CREDENTIAL_MISSING` (no credential on this machine), `E_CREDENTIAL_SHAPE` (it does not read, is not in its
shape, an earlier version's record among them, or the row the key opens holds another master key than this
machine's vault; it was removed), `E_CREDENTIAL_PASS_MISSING` (no program key brought: `ERAVON_CLI_PASS` unset or
empty), `E_CREDENTIAL_PASS_UNKNOWN` (the key brought opens no row: never added, deleted, or not in a key's form; never
the key in `detail`). Nothing is written in any of these.

**Queue only holds the command line's own sends too, while it writes through the desktop.** While the command line
writes through the desktop and its 「命令行上链」 is queue only (section 11), a verb that signs or sends (the same list
section 11 names) that opens the vault itself (with `--passcode`, a passcode file, or `mcp`'s key road) is refused the
moment its vault opens, nothing read, signed or sent: `E_V_DOWN`, `layer` `desk`, `downToken` `E_CLI_QUEUE_ONLY`, exit 1,
the sentence in the system's language pointing at `--desktop`, where the request waits for the person's approval on the
card. Send automatically (the default) changes nothing. Writing alone with the credential, or both ways off, the cell is
not in force: every signature and send goes on as sending automatically. A verb that neither signs nor sends runs
either way.

**A direct send's record.** Every verb sent straight from this command line (`buyer-wallet-send` and the others with
`--send true` without `--desktop`) keeps, in this user's machine folder, one small file per transaction it signs:
its nonce and hash, the fees and gas limit, and the two accounts. Each file is sealed under a key derived from the
sending key and the record's folder: the same command run again with the same key reads it back and asks its
endpoints about those hashes before anything new is signed; whoever reads the machine folder without that key reads
neither nonce, transaction nor account. A record left in the clear by an earlier version still reads.

## 13 · `mcp`: the Model Context Protocol

`eravon mcp` lets an AI app ask the command line through the Model Context Protocol, without a terminal. It is not
a door and holds no right of its own: each tool call is a verb of this command line, run as this same program in a
process of its own with its arguments laid out as a person would type them, and its answer is that process's answer.
Its two flags are only handed on, each a path as given, never read here: `--rest-keys` (to every call whose verb takes
it) and `--passcode-file` (the key road, below); any other flag is misuse (exit 2, zero bytes).

**Transport.** Standard input and standard output only, one JSON-RPC 2.0 message per line, each line ending in one
line end (section 1, rule 9). Nothing listens on a port or a local channel and nothing is written to a file; lines
for people never go to stdout. JSON-RPC's error codes are negative: an error's `code` is written with its sign, the
one number of a message outside canonical JSON's integers. When the input closes, the call being done finishes and
`mcp` exits 0.

**Versions and methods.** `2025-11-25` and `2025-06-18` are spoken: `initialize` asking for either is answered with
it, asking for another with `2025-11-25`, and the client decides whether to go on. The one capability is `tools`
(`listChanged` false); `serverInfo` is `eravon` and this program's version. The methods are `initialize`,
`notifications/initialized`, `ping`, `tools/list`, `tools/call` and `notifications/cancelled`; any other is answered
`-32601`. A message is read by the canonical reader: a number that is not one of its integers (a sign, a fraction, an
exponent, past 2^53 − 1), a container past depth 128 or a member given twice is answered `-32600` with `data` naming
the token and where it stands (`at`, member names and places joined by `.`); a line that is not JSON is answered
`-32700`. Members the protocol adds that this version does not know are passed over.

**Calls.** `tools/call` is done one at a time in the order calls come; `ping` and `initialize` are answered as they
come. A call is the verb its tool names with each parameter given as the flag of that name (`draft-file` as
`--draft-file`), a repeated flag (section 8's repeatable ones) once per value in the order given, stdin empty, the
environment `mcp`'s own (language and proxy variables with it), and no deadline. `mcp` never opens the vault nor reads
a sealed file; no passcode, key or other secret is ever a parameter. A secret here is a passcode or a key (a private
key, a key file, a recovery phrase); a node endpoint and a proxy address are configuration, and `settings-endpoints`
and `settings-proxy` take them as parameters.

**The way a write goes**, judged at each call by the same judgement as section 11 (`desk::writes_alone`): every write
tool is a verb of section 11; its `desktop` parameter is the desktop's data root and is required. While this machine
writes alone (its credential is in the machine folder, section 12) the call is the verb on that data root as `--data
<data root>` with the parameters given, run here with the credential; otherwise it is `--desktop <data root>` with the
flags of the verb's row there and no other (one given beside `desktop` that the row does not take is refused by name
before anything runs). The desktop's own gates stand: a
request that signs or sends goes where the desktop's 「命令行上链」 says (section 11); a locked desktop, a data root it
does not hold, or no desktop running is answered by the command as typed, with its code and sentence; `mcp` adds none.

**The key road** (`eravon mcp --passcode-file <file>`): a tool whose verb opens the vault, a read as much as a write,
goes into the data root its `desktop` parameter names as `--data <data root> --passcode-file <file>`, run here, before
the credential and the desktop; the file is read, if at all, by that one process. Every other tool goes the credential's
way or the desktop's as without the key road.

**The tools** are read off the verb table and this product's tool table (`mcp.rs` reads `verbs::HOME` and `ACCEPTS`
with the table in `mcptools.rs`; the tests pin the list):

| Tools | Parameters | Writes |
|---|---|---|
| `seller-terms-build` `seller-offer-sign` `seller-receipt-paste` `seller-dossier-export` `seller-statement-export` `seller-product-new` `seller-product-edit` `seller-product-save` `seller-product-link` `seller-product-qr` `seller-product-resign` `seller-candidate-add` `seller-candidate-remove` `seller-candidate-rename` `seller-seat-set` `seller-note-handle` `seller-export` `seller-seal` `seller-payways-set` `seller-product-listed` `seller-product-delete` `seller-product-export-proposal` `seller-pending-void` `seller-order-label` `seller-deliver-save` `seller-complaint-write` `buyer-open` `buyer-order-sign` `buyer-attach` `buyer-settle-sign` `buyer-seat-set` `buyer-note-handle` `buyer-export` `buyer-seal` `buyer-complaint-write`, and for each seat `settings-endpoints` `settings-network` `settings-zikaron` `settings-zikaron-link` `settings-zone` `settings-cli-path` `settings-proxy` `settings-token-add` `settings-token-remove` `settings-token-decimals` `settings-company` `settings-time-check` `settings-past-cases` | `desktop` and the verb's row in section 11 | yes, through the desktop |
| `seller-watch` `seller-deploy` `seller-expire` `seller-claim` `seller-refund` `seller-settle-offer` `seller-settle` `seller-confirm-bysig` `seller-commit` `seller-sweep` `seller-advance` `seller-redraw` `seller-product-publish` `seller-fund-setup` `seller-product-post` `seller-product-revoke` `buyer-pay` `buyer-deploy` `buyer-confirm` `buyer-cancel` `buyer-dispute` `buyer-settle` `buyer-commit` `buyer-advance` `buyer-redraw` `buyer-sweep` `buyer-withdraw-to` `buyer-wallet-send` `buyer-wallet-former-move` `buyer-expire` `seller-wallet-send` `seller-wallet-former-move` | `desktop` and the verb's row in section 11 | yes, through the desktop; with `send` `true` it sends from this seat's key where the desktop's 「命令行上链」 lets it (`destructiveHint`, `openWorldHint`) |
| `seller-vault-derive` `seller-vault-accounts` `seller-payout-show` `seller-history` `seller-zikaron-status` `seller-zikaron-kits` `seller-product-list` `seller-product-show` `seller-product-live` `seller-candidate-list` `seller-candidate-show` `seller-complaint-open` `seller-order-list` `seller-order-show` `seller-fund-check` `buyer-vault-derive` `buyer-vault-accounts` `buyer-payout-show` `buyer-history` `buyer-list` `buyer-show` `buyer-complaint-open` `buyer-offers` `buyer-wallet-balance` `buyer-wallet-tx` | `desktop` and the verb's row in section 11 | no: read through the desktop (`readOnlyHint`; `schema::door_reads`: the rows of section 11 that write, send and sign nothing) |
| `seller-vault-list` `buyer-vault-list` `seller-home-stand` `buyer-home-stand` `seller-terms-hash` `seller-terms-check` `seller-link-encode` `seller-link-decode` `buyer-choose` | the verb's row in section 8 less `passcode`, `writer`, `proxy` and `roots` | no |
| `contract` | none | no |

A tool's input schema says what a call must give (`required`, and `oneOf` or `anyOf` for a cell of several flags), read off
the verb's row (`verbs::required`, section 10): a read tool must give `data` and `now`, a tool through the desktop its
`desktop`.

No other verb is a tool: not a verb that needs a secret the desktop's door does not carry (the vault's own verbs,
`payout-set`, `backup-export`, `backup-restore`; the desktop answers them `E_ON_DESKTOP` whoever asks), not
`buyer-import` (typed, or sent through the desktop's door with `--desktop`),
not `seller-pending-bump` (the fee bump), not the direct send's `direct-check` and `direct-give-up`, not the key
rotation `vault-rotate` (done on the desktop or typed), and not a read verb outside section 11 that reads sealed data
(it needs the passcode). A parameter is a string, a repeated one a list of strings. A path
(`desktop`, and every flag of type `path` in section 8: `data`, `block`, `draft-file`, `export-proposal`, `file`,
`home`, `listing`, `machine`, `manifest-dir`, `manifest-file`, `out`, `out-pack`, `out-receipt`, `terms`) is taken
whole only. Each tool's description is one sentence of a closed table, in the system's language (section 3), with
nothing from a data root.

**Results.** The text is the process's stdout, the canonical JSON value as it came; `structuredContent` is
`{"answer":<that value>,"exit":<its exit code>}`. Two kinds are marked `isError`: the process exiting 2 (misuse:
stdout is empty, so the text is its two stderr lines), and a parameter `mcp` refuses itself before anything runs (a
path not whole, a parameter not the tool's, a value of the wrong kind, a write without `desktop`, a parameter the
desktop's way does not take), said in the same two lines (`E_ARGS` and the parameter's flag, `--desktop` for a write
without one, then the sentence; a parameter not the tool's by its place and length), with `exit` 2. A third is no
answer at all: the process ended without an exit code of section 2 (a crash, a signal) or could not be started; its
text is stderr (or `E_ARGS` and the sentence that the program could not be started), and it carries no
`structuredContent`. Exits 0, 1, 3 and 4 are answers, never errors. A tool name not in the table is answered `-32602`.

**Cancelling.** A read being done is stopped and not answered; a write being done is not stopped (a send cut halfway
cannot be undone) and is answered when done, so the client knows what was written; a call not started is not done.
The desktop's `CLOSED` is said as it is (what was started may have been done), never tried again.

**Data is data.** Notes, descriptions, documents and nodes' replies in an answer are passed as they came; nothing is
rewritten or picked out of them.

**For AI apps.** Settings > Command line and AI control, "Connect an AI app", copies the configuration that starts
this: `{"mcpServers":{"eravon":{"args":["mcp"],"command":"<this machine's eravon, its full path>"}}}`. The key is
grey where the command line cannot be reached from outside the app (a disk image opened in place, an AppImage). With
"With a credential" off (section 12) the copy holds no program key. With it on, the copy first adds a program key for
it past the same passcode, its note "Connect an AI app · <the moment>", and copies the configuration with that key in
its `env`, the key put in the clipboard that once and kept nowhere else; a key not added copies nothing. `mcp` hands its
environment to each call's process, so every write tool brings that key:

    {"mcpServers":{"eravon":{"args":["mcp"],"command":"<this machine's eravon, its full path>","env":{"ERAVON_CLI_PASS":"evp_<the key's 64 hex digits>"}}}}

Without it a write while this machine writes alone is answered `E_CREDENTIAL_PASS_MISSING`; one AI app, one key, so
deleting its row ends that app's writes alone.
