import { shortAddress } from './format';

test('shortAddress shortens long values', () => {
  expect(shortAddress('abcdefghijklmnop', 4)).toBe('abcd...mnop');
});

test('shortAddress returns original short value', () => {
  expect(shortAddress('short', 4)).toBe('short');
});
