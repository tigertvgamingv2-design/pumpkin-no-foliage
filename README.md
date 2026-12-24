# Pumpkin without foliage

A modified build of the [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) Minecraft server for
**Minecraft 26.4** that can:

- **generate worlds without foliage**: no trees, grass, flowers, vines, kelp or mushrooms
- **pregenerate a world**, so chunks are ready before players join

Use it to make a world and copy that world to your normal Pumpkin server, or run it as your server.

This is an unofficial build. Please don't report problems with it to the Pumpkin team.

## Make a world

1. Download `pumpkin-no-foliage.exe` (Windows, 64-bit) from the
   [latest release](../../releases/latest) and put it in a new, empty folder.
2. Open PowerShell in that folder and create the config file:

   ```powershell
   .\pumpkin-no-foliage.exe --init-settings
   ```

3. If you want a certain seed, change `seed` at the top of `pumpkin.toml`. Otherwise you get a random one.
4. Generate the world:

   ```powershell
   .\pumpkin-no-foliage.exe --no-foliage --pregenerate 2000
   ```

It shows its progress, saves, and stops by itself. The result is in the `world` folder.

Only one server can use a port at a time, so stop any Minecraft server running on the same PC first,
or change the ports in `pumpkin.toml`.

## Options

| Option | What it does |
| --- | --- |
| `--no-foliage` | New chunks generate without plants. Chunks that already exist are not changed. |
| `--pregenerate <radius>` | Generates every chunk within this many blocks of 0,0 in each direction, then saves and stops. From 1 to 100000. |
| `--all-dimensions` | Makes `--pregenerate` include the nether and the end. Without it, only the overworld is generated. |

Each option also works without `--no-foliage`, so you can pregenerate a normal world too.

To stop early, type `stop` and press Enter. Run the same command again to continue, or use a bigger radius to
extend the same world.

### How big should it be?

| Radius | Area | Chunks | Time | Disk space |
| --- | --- | --- | --- | --- |
| 2000 | 4000 x 4000 | 62,500 | 1.5 to 2.5 minutes | about 300 MB |
| 5000 | 10000 x 10000 | about 390,000 | 9 to 16 minutes | about 2 GB |
| 10000 | 20000 x 20000 | about 1.56 million | 35 to 65 minutes | about 7.5 GB |

The first row was measured on a PC with 32 threads and 32 GB of memory. The others are estimates from
it, and a slower PC will take longer.

## Use the world on your server

1. Stop your server and back up its current world.
2. Copy the `world` folder over, and set `seed` in the server's `pumpkin.toml` to the same seed.
3. Start the server and set a world border, so nobody walks out of the pregenerated area:

   ```
   /worldborder center 0 0
   /worldborder set 4000
   ```

   The border is the full width, so use twice your radius.

**Without a border, foliage comes back past the edge**, because a normal server generates new chunks
with plants. You can also run this build as your server and always start it with `--no-foliage`.

### Minecraft 26.4.1 servers

Newer Pumpkin builds for 26.4.1 refuse to load the world directly. Convert it first:

1. In the folder where you made the world, run:

   ```powershell
   .\pumpkin-no-foliage.exe --convert-world anvil
   ```

2. Copy `world` to the 26.4.1 server. In its `pumpkin.toml`, set `type = "anvil"` under
   `[world.chunk]`.
3. Start that server once with `--forceUpgrade`.

## What is and isn't removed

| Removed | Kept |
| --- | --- |
| Trees and leaves, including huge mushrooms and huge fungi | Terrain, biomes, caves, water and lava |
| Grass, ferns, flowers, bushes, leaf litter | Ores |
| Kelp, seagrass, lily pads, sugar cane, cactus, bamboo | Villages and all other structures |
| Vines, glow lichen, lush cave plants, moss | Snow, ice and dripstone |
| Nether plants, and chorus plants in the end | Mobs and animals |

You will still find a few plants in and around villages and other structures. They are part of the
building, like a tree in a village square.

A world with no trees has almost no wood outside of structures, so survival players may need another
way to get some.

## Build it yourself

For Linux, macOS, or if you would rather not run a downloaded exe. Install
[Rust](https://rustup.rs) and Git, then:

```
git clone https://github.com/tigertvgamingv2-design/pumpkin-no-foliage
cd pumpkin-no-foliage
cargo build --release -p pumpkin
```

The server is then in `target/release`. Only Windows has been tested. On Windows, run
`git config --global core.longpaths true` before cloning, because some file names are very long.

## How it works

Minecraft decorates each chunk in 11 steps, and nearly every plant is in one of them (vegetal
decoration). This build skips the plants in that step, plus three nether plants from another step. Every
feature has its own random seed, so leaving plants out doesn't reseed ores or structures.

The changes are in
[`feature_order.rs`](crates/pumpkin-world/src/generation/feature_order.rs) and
[`pregenerate.rs`](crates/pumpkin/src/pregenerate.rs), on top of Pumpkin commit
[`6f6321a`](https://github.com/Pumpkin-MC/Pumpkin/commit/6f6321a824462476d958f854b29c11bf005e6993).

It also fixes a rare hang in Pumpkin, where a chunk request could wait forever if another request finished
the same chunk at the same moment.

## Credits and licence

Pumpkin is made by the [Pumpkin team and contributors](https://github.com/Pumpkin-MC/Pumpkin). Their
original readme is in [README-PUMPKIN.md](README-PUMPKIN.md). This build uses the same licence,
[GPL-3.0](LICENSE).

Not affiliated with Mojang or Microsoft.
