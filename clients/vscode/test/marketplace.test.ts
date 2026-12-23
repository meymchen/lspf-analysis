import * as assert from 'node:assert/strict';
import * as fs from 'node:fs';
import * as path from 'node:path';
import test from 'node:test';

test('the extension icon fits the Visual Studio Marketplace size limit', () => {
  const root = path.resolve(__dirname, '../..');
  const { icon } = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
  const png = fs.readFileSync(path.join(root, icon));
  assert.equal(png.toString('ascii', 12, 16), 'IHDR');
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  assert.ok(width <= 1024 && height <= 1024, `${icon} is ${width}×${height}, maximum 1024×1024`);
});
