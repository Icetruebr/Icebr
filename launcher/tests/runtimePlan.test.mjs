import assert from 'node:assert/strict'
import test from 'node:test'
import { runtimePlan, supportsMfgUnlocker } from '../src/runtimePlan.ts'

const gpu = model => ({ vendorId: 0x10de, gpu: model })
const packages = ['agility', 'sdl', 'dlss', 'streamline', 'mfg'].map(id => ({
  id, status: 'Missing',
}))

test('MFG compatibility unlocker is limited to named RTX 20/30/40 GPUs', () => {
  for (const model of ['NVIDIA GeForce RTX 2060', 'NVIDIA GeForce RTX 3070 Ti', 'NVIDIA GeForce RTX 4080']) {
    assert.equal(supportsMfgUnlocker(gpu(model)), true, model)
  }
  for (const model of ['NVIDIA GeForce RTX 5060 Ti', 'NVIDIA GeForce RTX 5090', 'NVIDIA GeForce GTX 1080']) {
    assert.equal(supportsMfgUnlocker(gpu(model)), false, model)
  }
  assert.equal(supportsMfgUnlocker({ vendorId: 0x10de, gpu: null }), false)
  assert.equal(supportsMfgUnlocker({ vendorId: 0x1002, gpu: 'Radeon RX 7900 XTX' }), false)
})

test('RTX 50 keeps DLSS and Streamline recommendations without MFG Unlocker', () => {
  const result = runtimePlan(packages, gpu('NVIDIA GeForce RTX 5060 Ti'), {
    upscaler: 'dlss', generator: 'dlss', generation: '2x', rr: 'default', int8: false, unlocker: true,
  })
  const ids = result.recommended.map(pkg => pkg.id)
  assert.ok(ids.includes('dlss'))
  assert.ok(ids.includes('streamline'))
  assert.ok(!ids.includes('mfg'))
})

test('supported RTX 30 can still opt into MFG Unlocker', () => {
  const result = runtimePlan(packages, gpu('NVIDIA GeForce RTX 3070'), {
    upscaler: 'dlss', generator: 'dlss', generation: '2x', rr: 'default', int8: false, unlocker: true,
  })
  assert.ok(result.recommended.some(pkg => pkg.id === 'mfg'))
})
