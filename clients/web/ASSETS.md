# Windkiln browser artwork and audio

Windkiln contributors created the following visuals and sounds for this game. Original creative assets use [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The code that generates them uses the [project license](../../LICENSE).

| Source | Creation method |
| --- | --- |
| public/mill.svg | Hand-drawn vector pinwheel with four repeated sails |
| src/components/Wordmark.astro | Custom SVG letter outlines, layered bevels and wind trails |
| src/components/Block.astro | Sixteen original voxel inventory illustrations composed from isometric faces and material markings |
| src/game/tools.ts | Web Audio additive synthesis with three short resonances per wooden strike |

## Third-party material

The build bundles Latin subsets of Nunito and Lilita One from Fontsource (SIL Open Font License) and Lucide icons (ISC and MIT). The generated notices.txt contains their original license texts.

The optional voice path loads LiveKit Client and its worker (Apache 2.0). Their license is included in the generated notices. Voice testing uses a synthesized oscillator, with no audio recording.
