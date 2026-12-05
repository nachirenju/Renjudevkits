import { defineConfig } from "vite";
import { fileURLToPath } from "node:url";
import { readFile } from "node:fs/promises";
// wasm-bindgen web output is a prebuilt module, not a Vite source module.
export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  plugins: [
    {
      name: "prebuilt-wasm",
      configureServer(server) {
        server.middlewares.use((req, res, next) => {
          const name = req.url?.split("?")[0];
          if (
            name !== "/wasm/renju_wasm.js" &&
            name !== "/wasm/renju_wasm_bg.wasm" &&
            name !== "/wasm/tactics-worker.js"
          )
            return next();
          readFile(new URL(`./public${name}`, import.meta.url))
            .then((bytes) => {
              res.setHeader(
                "Content-Type",
                name.endsWith(".wasm") ? "application/wasm" : "text/javascript",
              );
              res.end(bytes);
            })
            .catch(next);
        });
      },
    },
  ],
  server: { port: 1420, strictPort: true },
  build: { outDir: "dist", emptyOutDir: true },
});
