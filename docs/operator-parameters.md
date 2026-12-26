# Operator parameters in Archie Capture

Live 12.4.25b4 returned 195 unique names through the Extensions SDK. Of these, 53 expose named choices and 142 report `isQuantized = false`. This snapshot describes the instrument used in the [waveform test](memories/operator.md). Read the current instance again before making edits.

Indices are zero-based. Values use the SDK’s internal scale and are rounded here to six significant figures. The current value and SDK default can differ. Choices are in index order starting at zero. The four Fix On names end in a space, marked below with ␠. Use `bazel run //:music -- operator list` for exact strings, short labels and full precision.

## Global controls

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 0 | `Device On` | 0 | 1 | 1 | 0 | Off, On |
| 1 | `Algorithm` | 0 | 10 | 0 | 0 | Alg. 1, Alg. 2, Alg. 3, Alg. 4, Alg. 5, Alg. 6, Alg. 7, Alg. 8, Alg. 9, Alg. 10, Alg. 11 |
| 2 | `Transpose` | -48 | 48 | 0 | 0 | — |
| 3 | `PB Range` | 0 | 24 | 5 | 5 | — |
| 4 | `Volume` | 0 | 1 | 0.4 | 0.55 | — |
| 5 | `Panorama` | -1 | 1 | 0 | 0 | — |
| 6 | `Pan < Key` | 0 | 100 | 0 | 0 | — |
| 7 | `Pan < Rnd` | 0 | 100 | 0 | 0 | — |
| 8 | `Tone` | 0 | 1 | 0.7 | 0.7 | — |
| 9 | `Spread` | 0 | 100 | 0 | 0 | — |
| 10 | `Glide On` | 0 | 1 | 0 | 0 | Off, On |
| 11 | `Glide Time` | 0 | 1 | 0.539794 | 0.539794 | — |

## Oscillator A

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 12 | `Osc-A On` | 0 | 1 | 1 | 0 | Off, On |
| 13 | `A Coarse` | 0 | 48 | 1 | 1 | — |
| 14 | `A Fine` | 0 | 1000 | 0 | 0 | — |
| 15 | `A Freq<Vel` | -100 | 100 | 0 | 0 | — |
| 16 | `A Quantize` | 0 | 1 | 1 | 0 | Off, On |
| 17 | `A Fix On␠` | 0 | 1 | 0 | 0 | Off, On |
| 18 | `A Fix Freq` | 0 | 1 | 0.434588 | 0.434588 | — |
| 19 | `A Fix Freq Mul` | 0 | 5 | 4 | 4 | — |
| 20 | `Osc-A Level` | 0 | 1 | 1 | 1 | — |
| 21 | `Osc-A Retrig` | 0 | 1 | 1 | 0 | Off, On |
| 22 | `Osc-A Phase` | 0 | 100 | 0 | 0 | — |
| 23 | `Osc-A Lev < Vel` | -100 | 100 | 50 | 0 | — |
| 24 | `Osc-A Lev < Key` | -100 | 100 | 0 | 0 | — |
| 25 | `Osc-A Wave` | 0 | 22 | 0 | 0 | Sine, Sine 4 Bit, Sine 8 Bit, Saw 3, Saw 4, Saw 6, Saw 8, Saw 16, Saw 32, Saw 64, Saw D, Square 3, Square 4, Square 6, Square 8, Square 16, Square 32, Square 64, Square D, Triangle, Noise Looped, Noise White, User |
| 26 | `Osc-A Feedb` | 0 | 100 | 0 | 0 | — |
| 27 | `Osc-A < Pe` | 0 | 1 | 1 | 0 | Off, On |
| 28 | `Osc-A < LFO` | 0 | 1 | 1 | 0 | Off, On |
| 29 | `Ae Attack` | 0 | 1 | 0 | 0 | — |
| 30 | `Ae Init` | 0 | 1 | 0 | 0 | — |
| 31 | `Ae Decay` | 0 | 1 | 0.627858 | 0.581428 | — |
| 32 | `Ae Peak` | 0 | 1 | 1 | 1 | — |
| 33 | `Ae Sustain` | 0 | 1 | 1 | 1 | — |
| 34 | `Ae Release` | 0 | 1 | 0.544575 | 0.355571 | — |
| 35 | `Ae Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 36 | `Ae Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 37 | `Ae Retrig` | 0 | 14 | 3 | 3 | — |
| 38 | `Ae R < Vel` | -100 | 100 | 0 | 0 | — |

## Oscillator B

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 39 | `Osc-B On` | 0 | 1 | 1 | 0 | Off, On |
| 40 | `B Coarse` | 0 | 48 | 1 | 1 | — |
| 41 | `B Fine` | 0 | 1000 | 0 | 0 | — |
| 42 | `B Freq<Vel` | -100 | 100 | 0 | 0 | — |
| 43 | `B Quantize` | 0 | 1 | 1 | 0 | Off, On |
| 44 | `B Fix On␠` | 0 | 1 | 0 | 0 | Off, On |
| 45 | `B Fix Freq` | 0 | 1 | 0.434588 | 0.434588 | — |
| 46 | `B Fix Freq Mul` | 0 | 5 | 4 | 4 | — |
| 47 | `Osc-B Level` | 0 | 1 | 0 | 0 | — |
| 48 | `Osc-B Retrig` | 0 | 1 | 1 | 0 | Off, On |
| 49 | `Osc-B Phase` | 0 | 100 | 0 | 0 | — |
| 50 | `Osc-B Lev < Vel` | -100 | 100 | 50 | 0 | — |
| 51 | `Osc-B Lev < Key` | -100 | 100 | 0 | 0 | — |
| 52 | `Osc-B Wave` | 0 | 22 | 0 | 0 | Sine, Sine 4 Bit, Sine 8 Bit, Saw 3, Saw 4, Saw 6, Saw 8, Saw 16, Saw 32, Saw 64, Saw D, Square 3, Square 4, Square 6, Square 8, Square 16, Square 32, Square 64, Square D, Triangle, Noise Looped, Noise White, User |
| 53 | `Osc-B Feedb` | 0 | 100 | 0 | 0 | — |
| 54 | `Osc-B < Pe` | 0 | 1 | 1 | 0 | Off, On |
| 55 | `Osc-B < LFO` | 0 | 1 | 1 | 0 | Off, On |
| 56 | `Be Attack` | 0 | 1 | 0 | 0 | — |
| 57 | `Be Init` | 0 | 1 | 0 | 0 | — |
| 58 | `Be Decay` | 0 | 1 | 0.544575 | 0.581428 | — |
| 59 | `Be Peak` | 0 | 1 | 1 | 1 | — |
| 60 | `Be Sustain` | 0 | 1 | 0.4 | 1 | — |
| 61 | `Be Release` | 0 | 1 | 0.544575 | 0.355571 | — |
| 62 | `Be Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 63 | `Be Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 64 | `Be Retrig` | 0 | 14 | 3 | 3 | — |
| 65 | `Be R < Vel` | -100 | 100 | 0 | 0 | — |

## Oscillator C

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 66 | `Osc-C On` | 0 | 1 | 1 | 0 | Off, On |
| 67 | `C Coarse` | 0 | 48 | 1 | 1 | — |
| 68 | `C Fine` | 0 | 1000 | 0 | 0 | — |
| 69 | `C Freq<Vel` | -100 | 100 | 0 | 0 | — |
| 70 | `C Quantize` | 0 | 1 | 1 | 0 | Off, On |
| 71 | `C Fix On␠` | 0 | 1 | 0 | 0 | Off, On |
| 72 | `C Fix Freq` | 0 | 1 | 0.434588 | 0.434588 | — |
| 73 | `C Fix Freq Mul` | 0 | 5 | 4 | 4 | — |
| 74 | `Osc-C Level` | 0 | 1 | 0 | 0 | — |
| 75 | `Osc-C Retrig` | 0 | 1 | 1 | 0 | Off, On |
| 76 | `Osc-C Phase` | 0 | 100 | 0 | 0 | — |
| 77 | `Osc-C Lev < Vel` | -100 | 100 | 50 | 0 | — |
| 78 | `Osc-C Lev < Key` | -100 | 100 | 0 | 0 | — |
| 79 | `Osc-C Wave` | 0 | 22 | 0 | 0 | Sine, Sine 4 Bit, Sine 8 Bit, Saw 3, Saw 4, Saw 6, Saw 8, Saw 16, Saw 32, Saw 64, Saw D, Square 3, Square 4, Square 6, Square 8, Square 16, Square 32, Square 64, Square D, Triangle, Noise Looped, Noise White, User |
| 80 | `Osc-C Feedb` | 0 | 100 | 0 | 0 | — |
| 81 | `Osc-C < Pe` | 0 | 1 | 1 | 0 | Off, On |
| 82 | `Osc-C < LFO` | 0 | 1 | 1 | 0 | Off, On |
| 83 | `Ce Attack` | 0 | 1 | 0 | 0 | — |
| 84 | `Ce Init` | 0 | 1 | 0 | 0 | — |
| 85 | `Ce Decay` | 0 | 1 | 0.544575 | 0.581428 | — |
| 86 | `Ce Peak` | 0 | 1 | 1 | 1 | — |
| 87 | `Ce Sustain` | 0 | 1 | 0.4 | 1 | — |
| 88 | `Ce Release` | 0 | 1 | 0.544575 | 0.355571 | — |
| 89 | `Ce Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 90 | `Ce Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 91 | `Ce Retrig` | 0 | 14 | 3 | 3 | — |
| 92 | `Ce R < Vel` | -100 | 100 | 0 | 0 | — |

## Oscillator D

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 93 | `Osc-D On` | 0 | 1 | 1 | 0 | Off, On |
| 94 | `D Coarse` | 0 | 48 | 1 | 1 | — |
| 95 | `D Fine` | 0 | 1000 | 0 | 0 | — |
| 96 | `D Freq<Vel` | -100 | 100 | 0 | 0 | — |
| 97 | `D Quantize` | 0 | 1 | 1 | 0 | Off, On |
| 98 | `D Fix On␠` | 0 | 1 | 0 | 0 | Off, On |
| 99 | `D Fix Freq` | 0 | 1 | 0.434588 | 0.434588 | — |
| 100 | `D Fix Freq Mul` | 0 | 5 | 4 | 4 | — |
| 101 | `Osc-D Level` | 0 | 1 | 0 | 0 | — |
| 102 | `Osc-D Retrig` | 0 | 1 | 1 | 0 | Off, On |
| 103 | `Osc-D Phase` | 0 | 100 | 0 | 0 | — |
| 104 | `Osc-D Lev < Vel` | -100 | 100 | 50 | 0 | — |
| 105 | `Osc-D Lev < Key` | -100 | 100 | 0 | 0 | — |
| 106 | `Osc-D Wave` | 0 | 22 | 0 | 0 | Sine, Sine 4 Bit, Sine 8 Bit, Saw 3, Saw 4, Saw 6, Saw 8, Saw 16, Saw 32, Saw 64, Saw D, Square 3, Square 4, Square 6, Square 8, Square 16, Square 32, Square 64, Square D, Triangle, Noise Looped, Noise White, User |
| 107 | `Osc-D Feedb` | 0 | 100 | 0 | 0 | — |
| 108 | `Osc-D < Pe` | 0 | 1 | 1 | 0 | Off, On |
| 109 | `Osc-D < LFO` | 0 | 1 | 1 | 0 | Off, On |
| 110 | `De Attack` | 0 | 1 | 0 | 0 | — |
| 111 | `De Init` | 0 | 1 | 0 | 0 | — |
| 112 | `De Decay` | 0 | 1 | 0.544575 | 0.581428 | — |
| 113 | `De Peak` | 0 | 1 | 1 | 1 | — |
| 114 | `De Sustain` | 0 | 1 | 0.4 | 1 | — |
| 115 | `De Release` | 0 | 1 | 0.544575 | 0.355571 | — |
| 116 | `De Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 117 | `De Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 118 | `De Retrig` | 0 | 14 | 3 | 3 | — |
| 119 | `De R < Vel` | -100 | 100 | 0 | 0 | — |

## Time and pitch envelope

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 120 | `Time` | -100 | 100 | 0 | 0 | — |
| 121 | `Time < Key` | -100 | 100 | 0 | 0 | — |
| 122 | `Pe On` | 0 | 1 | 0 | 0 | Off, On |
| 123 | `Pe Attack` | 0 | 1 | 0 | 0 | — |
| 124 | `Pe Init` | -48 | 48 | 12 | 12 | — |
| 125 | `Pe A Slope` | -1 | 1 | 0 | 0 | — |
| 126 | `Pe Decay` | 0 | 1 | 0.544575 | 0.581428 | — |
| 127 | `Pe Peak` | -48 | 48 | 12 | 12 | — |
| 128 | `Pe D Slope` | -1 | 1 | 1 | 1 | — |
| 129 | `Pe Sustain` | -48 | 48 | 0 | 0 | — |
| 130 | `Pe Release` | 0 | 1 | 0.355571 | 0.355571 | — |
| 131 | `Pe End` | -48 | 48 | 0 | 0 | — |
| 132 | `Pe R Slope` | -1 | 1 | 1 | 1 | — |
| 133 | `Pe Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 134 | `Pe Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 135 | `Pe Retrig` | 0 | 14 | 3 | 3 | — |
| 136 | `Pe R < Vel` | -100 | 100 | 0 | 0 | — |
| 137 | `Pe Amount` | -1 | 1 | 1 | 0 | — |
| 138 | `Pe Amt A` | -100 | 100 | 100 | 100 | — |
| 139 | `Pe Dst B` | 0 | 23 | 0 | 0 | Off, OSC Volume A, OSC Volume B, OSC Volume C, OSC Volume D, OSC Crossfade A/C, OSC Crossfade B/D, OSC Feedback, OSC Fixed Frequency, FM Drive, Filter Freq, Filter Q (Legacy), Filter Res, Filter Morph, Filter Drive, Filter Envelope Amount, Shaper Drive, LFO Rate, LFO Amount, Aux Envelope Amount, Volume, Panorama, Tone, Time |
| 140 | `Pe Amt B` | -100 | 100 | 100 | 100 | — |

## LFO

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 141 | `LFO On` | 0 | 1 | 0 | 0 | Off, On |
| 142 | `LFO Type` | 0 | 6 | 0 | 0 | Sine, Square, Triangle, SwUp, SwDown, S&H, Noise |
| 143 | `LFO Range` | 0 | 2 | 0 | 0 | Low, High, Sync |
| 144 | `LFO Rate` | 0 | 127 | 100 | 64 | — |
| 145 | `LFO Sync` | 0 | 14 | 3 | 3 | — |
| 146 | `LFO R < K` | 0 | 1 | 0 | 0 | — |
| 147 | `LFO Retrigger` | 0 | 1 | 1 | 0 | Off, On |
| 148 | `LFO Amt` | 0 | 1 | 0.1 | 0.25 | — |
| 149 | `LFO Amt A` | -100 | 100 | 100 | 100 | — |
| 150 | `LFO Dst B` | 0 | 23 | 0 | 0 | Off, OSC Volume A, OSC Volume B, OSC Volume C, OSC Volume D, OSC Crossfade A/C, OSC Crossfade B/D, OSC Feedback, OSC Fixed Frequency, FM Drive, Filter Freq, Filter Q (Legacy), Filter Res, Filter Morph, Filter Drive, Filter Envelope Amount, Shaper Drive, LFO Rate, LFO Amount, Aux Envelope Amount, Volume, Panorama, Tone, Time |
| 151 | `LFO Amt B` | -100 | 100 | 100 | 100 | — |
| 152 | `LFO < Vel` | -1 | 1 | 0 | 0 | — |
| 153 | `LFO < Pe` | 0 | 1 | 1 | 0 | Off, On |
| 154 | `Le Attack` | 0 | 1 | 0 | 0 | — |
| 155 | `Le Init` | 0 | 1 | 0 | 0 | — |
| 156 | `Le Decay` | 0 | 1 | 0.581428 | 0.581428 | — |
| 157 | `Le Peak` | 0 | 1 | 1 | 1 | — |
| 158 | `Le Sustain` | 0 | 1 | 1 | 1 | — |
| 159 | `Le Release` | 0 | 1 | 0.355571 | 0.355571 | — |
| 160 | `Le End` | 0 | 1 | 0 | 0 | — |
| 161 | `Le Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 162 | `Le Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 163 | `Le Retrig` | 0 | 14 | 3 | 3 | — |
| 164 | `Le R < Vel` | -100 | 100 | 0 | 0 | — |

## Filter

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 165 | `Filter On` | 0 | 1 | 1 | 0 | Off, On |
| 166 | `Filter Type` | 0 | 4 | 0 | 0 | Lowpass, Highpass, Bandpass, Notch, Morph |
| 167 | `Filter Circuit - LP/HP` | 0 | 4 | 0 | 0 | Clean, OSR, MS2, SMP, PRD |
| 168 | `Filter Circuit - BP/NO/Morph` | 0 | 1 | 0 | 0 | Clean, OSR |
| 169 | `Filter Slope` | 0 | 1 | 1 | 0 | 12 dB, 24 dB |
| 170 | `Filter Freq` | 0 | 1 | 0.932621 | 0.437931 | — |
| 171 | `Filter Res` | 0 | 1.25 | 0.277778 | 0 | — |
| 172 | `Filter Morph` | 0 | 1 | 0 | 0 | — |
| 173 | `Filter Drive` | 0 | 24 | 0 | 0 | — |
| 174 | `Filt < Vel` | -100 | 100 | 0 | 0 | — |
| 175 | `Filt < Key` | -200 | 200 | 100 | 0 | — |
| 176 | `Fe Amount` | -100 | 100 | 0 | 0 | — |
| 177 | `Filt < LFO` | 0 | 1 | 0 | 0 | Off, On |
| 178 | `Fe Attack` | 0 | 1 | 0 | 0 | — |
| 179 | `Fe Init` | 0 | 1 | 0 | 0 | — |
| 180 | `Fe A Slope` | -1 | 1 | 0 | 0 | — |
| 181 | `Fe Decay` | 0 | 1 | 0.581428 | 0.581428 | — |
| 182 | `Fe Peak` | 0 | 1 | 1 | 1 | — |
| 183 | `Fe D Slope` | -1 | 1 | 1 | 1 | — |
| 184 | `Fe Sustain` | 0 | 1 | 0 | 0 | — |
| 185 | `Fe Release` | 0 | 1 | 0.355571 | 0.355571 | — |
| 186 | `Fe End` | 0 | 1 | 0 | 0 | — |
| 187 | `Fe R Slope` | -1 | 1 | 1 | 1 | — |
| 188 | `Fe Mode` | 0 | 4 | 0 | 0 | None, Loop, Beat, Sync, Trigger |
| 189 | `Fe Loop` | 0 | 1 | 0.539794 | 0.539794 | — |
| 190 | `Fe Retrig` | 0 | 14 | 3 | 3 | — |
| 191 | `Fe R < Vel` | -100 | 100 | 0 | 0 | — |

## Shaper

| Index | SDK name | Min | Max | Current | Default | Choices |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 192 | `Shaper Type` | 0 | 4 | 0 | 0 | Off, Soft, Hard, Sine, 4Bit |
| 193 | `Shaper Mix` | 0 | 100 | 100 | 100 | — |
| 194 | `Shaper Drive` | -12 | 12 | 0 | 0 | — |
