// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
const json = path => JSON.parse(readFileSync(path))
const control = json(new URL('../mixed-bundle/evidence.json', import.meta.url))
const rows = json(new URL('evidence.json', import.meta.url))
const [dir] = process.argv.slice(2)
const elf = readFileSync(dir + '/program.elf')
assert.equal(elf.length, 7064)
assert.equal(createHash('sha256').update(elf).digest('hex'), 'd60e8a1482278a8121f42d79aed6f08722d706abca9deff356448908e87c7897')
assert.equal(json(dir + '/metadata.json').runtime.proof_plan.length, 41)
assert.equal(rows.length, 2)
assert.equal(control.length, rows.length)
for (const [index, row] of rows.entries()) {
  const previous = control[index]
  assert.equal(row.developer, 'compiled-source')
  assert.equal(row.architect, 'independent')
  assert.notEqual(row.transaction, previous.transaction)
  assert.notEqual(row.sha256, previous.sha256)
  assert.deepEqual(Object.keys(row.recipe.actions), Object.keys(previous.recipe.actions))
  for (const field of Object.keys(previous)) {
    if (['recipe', 'sha256', 'transaction'].includes(field)) continue
    assert.deepEqual(row[field], previous[field], row.step + '/' + field)
  }
}
console.log('Verified both assurance modes and the current executable across ' + rows.length + ' projections.')
