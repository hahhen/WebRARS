# WebRARS

## Local development
cd web
npm install
npm run dev

### To re-compile rars-core
cd rars-core
wasm-pack build --target web

### To install rars-core in case of error
cd web
npm remove rars-core
npm install ../rars-core/pkg