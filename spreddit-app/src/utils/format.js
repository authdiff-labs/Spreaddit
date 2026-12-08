export function shortAddress(value, chars = 6) {
  if (!value || value.length <= chars * 2) return value || '';
  return `${value.slice(0, chars)}...${value.slice(-chars)}`;
}
