// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import assert from 'node:assert/strict'
const json = file => JSON.parse(readFileSync(file, 'utf8'))
const [option, repeat] = process.argv.slice(2)
const only = option === '--records-only'
const fresh = only ? repeat : option
const dir = fresh ? 'target/fresh-review' : 'target/mixed-review'
const ledger = json(fresh || 'research/failure-abi/signed.json')
const archived = json('research/mixed-bundle/evidence.json')
const rows = fresh ? json(only ? 'research/mixed-bundle/repeat-review.json' : `${dir}/evidence.json`) : archived
assert.equal(rows.length, 2)
for (const [i, r] of rows.entries()) {
  const trial = ledger.trials[i]
  const ref = trial.cellscript.released
  assert.equal(r.step, trial.fixture)
  assert.equal(r.bytes, i === 0 ? 2305 : 1961)
  assert.deepEqual(r.witness_bytes, i === 0 ? [85,1470,0] : [85,1294])
  assert.equal(ref.tx.witnesses[1], null)
  assert.deepEqual(r.members, i === 0 ? [['input',1],['input',2]] : [['input',1]])
  assert.equal(r.transaction, ref.tx_hash)
  assert.equal(ref.status.status, 'committed')
  assert.equal(r.compiler_artifacts, 1)
  assert.equal(r.developer, 'compiled-source')
  assert.equal(r.architect, 'independent')
  assert.equal(r.stale_commitments_rejected_per_mode, ref.tx.witnesses.length)
  assert.equal(r.wrong_script_rejected, true)
  if (fresh) {
    assert.equal(archived[i].step, r.step)
    assert.notEqual(archived[i].transaction, r.transaction)
    assert.notEqual(archived[i].sha256, r.sha256)
    assert.deepEqual(archived[i].witness_bytes, r.witness_bytes)
  }
  if (only) continue
  const meta = json(`${dir}/metadata.json`)
  assert.equal(meta.runtime.proof_plan.length, 41)
  const effects = meta.locks[0].effects
  assert.equal(effects.context_reads.length, 13)
  assert.deepEqual(effects.process_ops, ['exec'])
  for (const mode of ['developer','architect']) {
    const sdk = await import(`../../${dir}/${mode}-sdk/src/index.ts`)
    assert.equal(sdk.encodeEntryWitness('lock', 'unlock', []).length, 0)
    const checked = json(`${dir}/${r.step}-${mode}.json`)
    assert.deepEqual(checked.roles.map(role => [role.location,role.index]), r.members)
    assert.deepEqual(checked.artifacts[0].deployment.script, r.recipe.actions[r.step].entry.script)
    const raw = checked.transaction.witnesses.map(w => w.raw.bytes)
    assert.deepEqual(raw.map(w => (w.length - 2) / 2), r.witness_bytes)
    assert.equal('0x' + createHash('sha256').update(Buffer.from(raw[1].slice(2), 'hex')).digest('hex'), trial.unlock_sha256)
    raw[1] = null
    assert.deepEqual(raw, ref.tx.witnesses)
  }
}
console.log(option === '--records-only' ? 'Saved receipts agree.' : 'Both generated SDKs and all witness commitments agree.')
