# What the server listens with

`ears.bin` is baked into the server. It is the small English model of [Whisper](https://github.com/openai/whisper), `tiny.en`, which OpenAI has published under the MIT licence below: its weights as whole numbers of 8 bits, and only those pieces of words that are likely to be said in the game. `../src/ears.rs` works it out, with nothing else, and [docs/server.md](../../docs/server.md#voices) says what it is for.

`pack.py` made it, and says how. The three `.voice` files are a few words from a machine that reads aloud ([Piper](https://github.com/OHF-Voice/piper1-gpl), the voices of LibriTTS-R, CC BY 4.0), for the test that listens to them.

```
MIT License

Copyright (c) 2022 OpenAI

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
