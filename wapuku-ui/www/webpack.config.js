const CopyWebpackPlugin = require('copy-webpack-plugin');

module.exports = {
 
  mode: "development",
  plugins: [
    new CopyWebpackPlugin({
      patterns: [{ from: 'data', to: 'data' }],
    }),

  ],
  experiments: {
    asyncWebAssembly: true
  },
  watchOptions: {
    aggregateTimeout: 1000,
    poll: 2000,
  }
};
