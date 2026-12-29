import assert from 'node:assert/strict';
import test from 'node:test';
import { findPaths, folderFromPrompt } from '../src/renderer/file-paths.js';

const summary = (text) => findPaths(text).map(({ path, line, column }) => [path, line, column]);

test('paths are found with their position', () => {
  assert.deepEqual(summary('at src/main/index.js:42:7 failed'), [['src/main/index.js', 42, 7]]);
  assert.deepEqual(summary('C:\\work\\a.cs(12,3): error'), [['C:\\work\\a.cs', 12, 3]]);
  assert.deepEqual(summary('README.md 를 고치고 문서/설명서.md.'), [['README.md', 0, 0], ['문서/설명서.md', 0, 0]]);
});

test('the range covers exactly the path and its position', () => {
  const text = 'see ./a/b.py:9, ok';
  const [{ index, length }] = findPaths(text);
  assert.equal(text.slice(index, index + length), './a/b.py:9');
});

test('urls, network paths and plain words are ignored', () => {
  assert.deepEqual(summary('https://example.com/a/b.html'), []);
  assert.deepEqual(summary('\\\\server\\share\\a.txt //server/a.txt'), []);
  assert.deepEqual(summary('hello world 1.5 12:30'), []);
});

test('the folder is read from pwsh and cmd prompts', () => {
  assert.equal(folderFromPrompt('(base) PS C:\\work\\my app> dir'), 'C:\\work\\my app');
  assert.equal(folderFromPrompt('C:\\Users\\me>dir'), 'C:\\Users\\me');
  assert.equal(folderFromPrompt('error in C:\\work> x'), null);
});
