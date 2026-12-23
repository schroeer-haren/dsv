FROM node:26-slim
WORKDIR /app
COPY . .
ENV NEXT_TELEMETRY_DISABLED=1
RUN npm install --no-audit --no-fund --loglevel=error \
 && cp node_modules/@schroeer-haren/dsv/web/dsv.wasm app/edge/ \
 && npx next build
COPY test.dsv7 /daten/test.dsv7
# `standalone` enthält nur, was Next.js als benötigt erkennt, also auch das native Modul.
CMD ["node", ".next/standalone/server.js"]
