export default {
  output: 'standalone',
  // Die einzige nötige Einstellung. Ohne sie scheitert schon `next build`.
  serverExternalPackages: ['@schroeer-haren/dsv'],
};
