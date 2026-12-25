
## sched

| case | build | main | branch | branch range | release | release range |
| --- | --- | --- | --- | --- | --- | --- |
| files iouring join 4096 | aligned | 0.5799 | +3.0% | -7.2%…+4.7% | +0.4% | -2.3%…+5.2% |
| files iouring join 4096 | default | 0.5619 | +3.4% | -1.0%…+8.7% | +2.3% | -7.1%…+4.6% |
| files iouring join 65536 | aligned | 0.07135 | -0.2% | -2.8%…+0.6% | -1.0% | -2.3%…-0.4% |
| files iouring join 65536 | default | 0.07114 | +0.2% | -2.0%…+1.0% | -0.2% | -2.5%…+0.7% |
| files iouring serial 4096 | aligned | 0.9447 | -1.6% | -2.7%…+1.0% | -0.3% | -6.0%…+1.7% |
| files iouring serial 4096 | default | 0.9324 | +0.4% | -10.3%…+3.6% | -4.0% | -4.2%…+3.3% |
| files iouring serial 65536 | aligned | 0.09016 | +0.3% | -1.2%…+0.7% | -0.2% | -1.5%…+1.4% |
| files iouring serial 65536 | default | 0.09003 | +0.0% | -0.4%…+1.2% | -0.2% | -0.6%…+1.0% |
| files iouring submit 4096 | aligned | 0.5836 | -3.0% | -6.6%…+0.5% | -0.7% | -2.8%…+0.9% |
| files iouring submit 4096 | default | 0.5836 | -1.7% | -10.1%…+7.2% | -2.9% | -4.6%…+6.8% |
| files iouring submit 65536 | aligned | 0.07246 | +0.0% | -1.3%…+0.8% | -0.4% | -2.8%…+1.2% |
| files iouring submit 65536 | default | 0.07253 | -0.2% | -1.1%…+0.2% | -0.5% | -1.2%…+0.6% |
| files native join 4096 | aligned | 0.6159 | +4.5% | -5.5%…+9.8% | +5.6% | +3.4%…+9.5% |
| files native join 4096 | default | 0.663 | -0.1% | -5.2%…+8.6% | -1.1% | -5.4%…+5.8% |
| files native join 65536 | aligned | 0.08946 | -0.3% | -5.1%…+2.4% | -0.9% | -2.4%…+3.1% |
| files native join 65536 | default | 0.08998 | +1.8% | -2.0%…+3.3% | -1.8% | -2.6%…+3.7% |
| files native serial 4096 | aligned | 0.9613 | -0.3% | -3.7%…+1.3% | -0.6% | -2.8%…+0.4% |
| files native serial 4096 | default | 0.9559 | -0.1% | -2.6%…+1.5% | +0.2% | -2.9%…+1.2% |
| files native serial 65536 | aligned | 0.1058 | +0.5% | -0.3%…+1.5% | -0.1% | -1.5%…+3.9% |
| files native serial 65536 | default | 0.1056 | +1.4% | -0.6%…+3.6% | +1.5% | +0.8%…+3.4% |
| files native submit 4096 | aligned | 0.6737 | -1.5% | -6.6%…-0.1% | -2.1% | -5.7%…+0.0% |
| files native submit 4096 | default | 0.6726 | -0.0% | -1.9%…+4.7% | -0.8% | -2.4%…+0.6% |
| files native submit 65536 | aligned | 0.08684 | +3.0% | -2.2%…+5.3% | -0.6% | -1.1%…+2.2% |
| files native submit 65536 | default | 0.08834 | +2.1% | -6.7%…+9.0% | -1.9% | -7.7%…+1.3% |
| files tokio join 4096 | aligned | 0.5498 | +6.0% | +0.4%…+17.0% | +1.2% | -4.4%…+8.7% |
| files tokio join 4096 | default | 0.5731 | -11.8% | -16.1%…+9.1% | -5.9% | -9.9%…+4.6% |
| files tokio join 65536 | aligned | 0.08837 | +0.3% | -5.2%…+4.8% | -0.5% | -3.5%…+7.4% |
| files tokio join 65536 | default | 0.09003 | -1.4% | -7.1%…+4.2% | +0.3% | -3.7%…+10.8% |
| files tokio serial 4096 | aligned | 0.9 | +0.1% | -0.5%…+0.5% | -0.4% | -0.6%…+0.4% |
| files tokio serial 4096 | default | 0.9011 | -1.2% | -4.0%…+0.7% | -1.0% | -2.2%…+2.2% |
| files tokio serial 65536 | aligned | 0.1093 | -0.2% | -1.1%…+2.7% | +0.1% | -0.4%…+0.4% |
| files tokio serial 65536 | default | 0.1081 | +0.4% | -2.1%…+1.2% | +2.2% | -4.1%…+2.9% |
| files tokio submit 4096 | aligned | 0.723 | -0.5% | -1.6%…+11.4% | -2.1% | -2.9%…+2.6% |
| files tokio submit 4096 | default | 0.7048 | -0.2% | -4.5%…+3.7% | -0.3% | -9.2%…+2.9% |
| files tokio submit 65536 | aligned | 0.08639 | +0.8% | -4.0%…+5.5% | +0.2% | -4.9%…+4.2% |
| files tokio submit 65536 | default | 0.08671 | +1.4% | -2.6%…+7.8% | +1.5% | -2.2%…+4.5% |
| leases 1t frozen | aligned | 1.073 | -26.8% | -27.3%…-26.4% | -26.4% | -27.3%…-25.9% |
| leases 1t frozen | default | 1.04 | -24.8% | -25.1%…-24.2% | -23.4% | -23.5%…-22.7% |
| leases 1t plain | aligned | 0.5508 | -15.1% | -16.5%…-13.5% | -15.5% | -16.9%…-14.8% |
| leases 1t plain | default | 0.553 | -17.1% | -17.6%…-15.3% | -14.0% | -15.2%…-13.9% |
| leases 2t frozen | aligned | 2.841 | -14.7% | -17.9%…-5.3% | -15.2% | -19.5%…-6.8% |
| leases 2t frozen | default | 2.802 | -9.0% | -14.1%…-6.1% | -7.8% | -19.2%…-2.7% |
| leases 2t plain | aligned | 1.879 | -2.4% | -9.9%…+9.6% | +0.1% | -9.4%…+8.7% |
| leases 2t plain | default | 1.835 | -4.8% | -10.1%…+0.9% | -6.2% | -14.1%…+7.7% |
| pipeline copy 4096 | aligned | 0.2512 | +0.1% | -2.1%…+1.9% | +1.1% | -0.2%…+2.0% |
| pipeline copy 4096 | default | 0.2569 | -1.1% | -2.5%…+1.8% | -0.6% | -3.3%…+0.7% |
| pipeline copy 65536 | aligned | 0.6178 | -0.3% | -0.9%…+0.1% | -1.1% | -2.2%…-0.3% |
| pipeline copy 65536 | default | 0.6172 | +0.1% | -1.5%…+1.6% | -0.7% | -1.4%…+0.4% |
| pipeline fixed-zc 4096 | aligned | 0.2622 | -0.7% | -1.0%…+0.4% | -1.1% | -2.0%…+0.2% |
| pipeline fixed-zc 4096 | default | 0.2625 | -0.3% | -1.6%…+0.9% | -0.6% | -1.3%…+0.1% |
| pipeline fixed-zc 65536 | aligned | 0.7398 | -0.3% | -0.5%…+0.1% | -0.5% | -1.1%…+4.4% |
| pipeline fixed-zc 65536 | default | 0.744 | +0.3% | -0.4%…+1.1% | -0.0% | -1.3%…+0.8% |
| pipeline registered-copy 4096 | aligned | 0.2508 | +0.2% | -2.9%…+3.3% | +0.3% | -3.0%…+1.2% |
| pipeline registered-copy 4096 | default | 0.254 | -1.6% | -3.0%…-0.1% | -0.2% | -4.0%…+2.5% |
| pipeline registered-copy 65536 | aligned | 0.6189 | -0.6% | -1.4%…-0.2% | -0.6% | -1.4%…-0.1% |
| pipeline registered-copy 65536 | default | 0.6165 | +0.1% | -0.8%…+0.5% | -0.2% | -1.2%…+1.2% |
| pipeline zc 4096 | aligned | 0.2646 | +0.4% | -1.1%…+2.0% | -1.0% | -1.8%…+1.7% |
| pipeline zc 4096 | default | 0.2658 | +0.0% | -1.9%…+0.2% | -0.4% | -1.7%…+0.5% |
| pipeline zc 65536 | aligned | 0.7504 | -0.5% | -4.4%…+0.6% | -0.3% | -1.1%…+0.1% |
| pipeline zc 65536 | default | 0.7509 | -0.2% | -1.1%…+0.4% | -0.5% | -1.5%…+2.9% |
| sockets iouring multi 64 | aligned | 1.092 | -0.8% | -1.1%…+4.9% | -0.2% | -2.7%…+1.6% |
| sockets iouring multi 64 | default | 1.081 | +0.3% | -0.9%…+1.6% | +1.3% | -0.1%…+3.3% |
| sockets iouring multi 65536 | aligned | 2.919 | +0.0% | -2.6%…+1.1% | -0.6% | -2.7%…+0.3% |
| sockets iouring multi 65536 | default | 2.917 | +1.3% | -1.8%…+2.0% | +0.1% | -1.6%…+1.0% |
| sockets iouring multi-retain 64 | aligned | 1.083 | +0.5% | -0.7%…+0.6% | -0.1% | -2.4%…+0.2% |
| sockets iouring multi-retain 64 | default | 1.088 | -0.0% | -0.9%…+1.0% | -0.2% | -0.7%…+1.0% |
| sockets iouring multi-retain 65536 | aligned | 2.924 | +0.1% | -1.2%…+0.9% | +0.5% | -0.7%…+1.4% |
| sockets iouring multi-retain 65536 | default | 2.92 | +1.1% | -1.2%…+1.4% | +0.7% | +0.4%…+1.1% |
| sockets iouring pool 64 | aligned | 1.14 | -0.7% | -1.4%…+2.6% | -0.3% | -2.5%…+0.7% |
| sockets iouring pool 64 | default | 1.127 | +0.3% | -1.0%…+2.8% | +1.6% | +0.4%…+2.0% |
| sockets iouring pool 65536 | aligned | 3.009 | -0.5% | -1.2%…+1.3% | -1.0% | -1.1%…+0.0% |
| sockets iouring pool 65536 | default | 2.988 | -0.2% | -0.7%…+1.0% | +0.3% | -1.0%…+1.1% |
| sockets iouring shared 64 | aligned | 1.143 | -1.4% | -3.3%…-0.6% | -1.3% | -2.4%…-0.4% |
| sockets iouring shared 64 | default | 1.131 | -0.6% | -2.0%…+1.5% | +0.1% | -2.6%…+2.9% |
| sockets iouring shared 65536 | aligned | 2.999 | -0.9% | -2.0%…+0.0% | +0.0% | -1.3%…+0.5% |
| sockets iouring shared 65536 | default | 2.997 | +0.0% | -0.6%…+0.4% | +0.1% | -0.2%…+1.0% |
| sockets native pool 64 | aligned | 1.102 | -0.3% | -1.3%…+2.9% | -0.9% | -2.3%…+4.7% |
| sockets native pool 64 | default | 1.115 | -2.0% | -2.8%…+0.4% | +0.6% | -0.9%…+1.8% |
| sockets native pool 65536 | aligned | 2.938 | +0.2% | -0.0%…+1.3% | +0.5% | -0.6%…+0.9% |
| sockets native pool 65536 | default | 2.945 | +0.1% | -0.5%…+0.9% | -0.3% | -2.0%…+1.8% |
| sockets native shared 64 | aligned | 1.112 | +0.9% | -1.3%…+2.0% | -0.3% | -1.6%…+1.5% |
| sockets native shared 64 | default | 1.106 | +0.4% | -2.9%…+0.9% | +0.2% | -1.1%…+3.1% |
| sockets native shared 65536 | aligned | 2.972 | -0.9% | -1.5%…+0.1% | -0.7% | -1.8%…+0.4% |
| sockets native shared 65536 | default | 2.964 | -0.9% | -1.2%…+0.9% | -0.5% | -0.5%…+1.1% |
| sockets tokio pool 64 | aligned | 1.147 | +0.5% | -1.9%…+3.1% | +0.6% | -1.9%…+2.5% |
| sockets tokio pool 64 | default | 1.145 | +0.2% | -2.1%…+1.2% | +1.5% | -2.2%…+3.6% |
| sockets tokio pool 65536 | aligned | 2.965 | +0.9% | -0.5%…+1.1% | +0.7% | -0.1%…+2.3% |
| sockets tokio pool 65536 | default | 3 | -0.3% | -0.6%…+0.3% | -0.5% | -1.2%…+1.1% |
| sockets tokio shared 64 | aligned | 1.165 | -0.7% | -5.9%…+3.5% | -0.6% | -4.7%…+1.9% |
| sockets tokio shared 64 | default | 1.147 | +0.9% | -0.5%…+1.7% | +0.1% | -1.3%…+1.6% |
| sockets tokio shared 65536 | aligned | 2.989 | +0.0% | -1.0%…+0.2% | +0.3% | -0.4%…+1.9% |
| sockets tokio shared 65536 | default | 3.007 | +0.3% | -0.7%…+1.5% | -0.5% | -1.3%…+2.3% |

## micro

| case | build | main | branch | branch range | release | release range |
| --- | --- | --- | --- | --- | --- | --- |
| micro acquire | aligned | 39.06 | -12.8% | -16.1%…-12.3% | -12.9% | -14.5%…-11.6% |
| micro acquire | default | 39.64 | -13.7% | -18.0%…-8.3% | -17.7% | -19.1%…-15.8% |
| micro fence | aligned | 19.23 | -64.4% | -64.5%…-64.1% | -64.4% | -64.5%…-64.4% |
| micro fence | default | 18.91 | -61.1% | -61.7%…-60.3% | -60.8% | -61.8%…-59.7% |
| micro read | aligned | 4.03 | +0.1% | +0.0%…+4.6% | +0.2% | -0.1%…+4.3% |
| micro read | default | 5.253 | -0.2% | -1.1%…+0.2% | -0.0% | -1.9%…+2.1% |
| micro take_front | aligned | 39.23 | -6.0% | -7.1%…-2.4% | -6.7% | -7.8%…-1.4% |
| micro take_front | default | 37.27 | -5.2% | -6.8%…-4.7% | -6.5% | -7.7%…-6.0% |

## bodies

| case | build | main | branch | branch range | release | release range |
| --- | --- | --- | --- | --- | --- | --- |
| bodies pool=0 channel-1024/1024 | aligned | 1.639e+07 | +1.8% | +0.4%…+2.3% | +0.2% | -2.4%…+7.4% |
| bodies pool=0 channel-1024/1024 | default | 1.644e+07 | -1.4% | -7.9%…+1.7% | -1.7% | -8.6%…+2.9% |
| bodies pool=0 channel-16384/16384 | aligned | 4.32e+06 | +0.8% | -1.0%…+2.9% | +0.4% | -0.9%…+3.9% |
| bodies pool=0 channel-16384/16384 | default | 4.292e+06 | -0.3% | -0.9%…+2.0% | +0.1% | -1.4%…+3.5% |
| bodies pool=0 channel-4096/4096 | aligned | 7.741e+06 | +0.2% | -1.5%…+5.0% | -0.9% | -2.6%…+1.6% |
| bodies pool=0 channel-4096/4096 | default | 7.502e+06 | -0.1% | -1.5%…+2.8% | +0.3% | -0.2%…+4.2% |
| bodies pool=0 channel-64/64 | aligned | 1.921e+08 | +1.6% | -0.9%…+2.5% | -0.0% | -1.0%…+2.4% |
| bodies pool=0 channel-64/64 | default | 1.912e+08 | +0.4% | -0.4%…+0.8% | -0.5% | -1.7%…+2.7% |
| bodies pool=0 channel-8192/8192 | aligned | 5.506e+06 | +0.2% | -2.5%…+1.3% | +1.0% | -0.6%…+3.6% |
| bodies pool=0 channel-8192/8192 | default | 5.501e+06 | +1.0% | -0.5%…+1.5% | +0.0% | -1.5%…+3.1% |
| bodies pool=0 forward-chunked-8k/0 | aligned | 7.079e+06 | -0.6% | -2.4%…+4.7% | -0.4% | -1.8%…-0.2% |
| bodies pool=0 forward-chunked-8k/0 | default | 7.03e+06 | -0.8% | -5.2%…+1.3% | +0.4% | -4.8%…+0.9% |
| bodies pool=0 forward-chunked/0 | aligned | 6.099e+06 | +0.5% | -1.5%…+1.5% | +0.6% | -1.9%…+2.8% |
| bodies pool=0 forward-chunked/0 | default | 6.209e+06 | -0.4% | -1.7%…+1.1% | -0.6% | -1.6%…+1.1% |
| bodies pool=0 forward-length/0 | aligned | 5.704e+06 | -0.3% | -1.6%…+0.6% | +0.4% | +0.0%…+2.4% |
| bodies pool=0 forward-length/0 | default | 5.738e+06 | -0.2% | -1.0%…+0.5% | -0.1% | -1.1%…+2.6% |
| bodies pool=0 read-chunked-64k/16384 | aligned | 4.044e+06 | +0.2% | -2.1%…+3.6% | +2.2% | -1.9%…+2.5% |
| bodies pool=0 read-chunked-64k/16384 | default | 4.033e+06 | +1.2% | -1.9%…+2.1% | +0.7% | -2.1%…+3.1% |
| bodies pool=0 read-chunked-64k/65536 | aligned | 4.02e+06 | +0.3% | -1.0%…+2.6% | +0.6% | -0.8%…+2.4% |
| bodies pool=0 read-chunked-64k/65536 | default | 4.019e+06 | -1.5% | -2.2%…+4.7% | -0.7% | -1.8%…+2.7% |
| bodies pool=0 read-chunked-8k/16384 | aligned | 5.001e+06 | -0.8% | -1.3%…+0.6% | -1.9% | -2.0%…+1.1% |
| bodies pool=0 read-chunked-8k/16384 | default | 5.007e+06 | +0.9% | -2.4%…+1.8% | +0.4% | -2.0%…+4.7% |
| bodies pool=0 read-chunked-8k/65536 | aligned | 4.973e+06 | -0.8% | -2.0%…-0.0% | -0.6% | -1.4%…+2.0% |
| bodies pool=0 read-chunked-8k/65536 | default | 4.971e+06 | +0.7% | -3.4%…+2.0% | +0.2% | -2.0%…+0.7% |
| bodies pool=0 read-length/16384 | aligned | 3.742e+06 | -0.6% | -1.6%…+1.0% | -0.3% | -1.4%…+0.3% |
| bodies pool=0 read-length/16384 | default | 3.745e+06 | -1.7% | -3.3%…-0.6% | -1.2% | -1.7%…+0.8% |
| bodies pool=0 read-length/65536 | aligned | 3.829e+06 | -1.5% | -3.2%…+0.2% | -0.5% | -3.7%…+1.1% |
| bodies pool=0 read-length/65536 | default | 3.754e+06 | +0.7% | -1.0%…+3.2% | +2.3% | -1.4%…+2.6% |
| bodies pool=0 respond-owned/1024 | aligned | 452.9 | +0.6% | -2.4%…+1.7% | +0.8% | -1.9%…+2.5% |
| bodies pool=0 respond-owned/1024 | default | 449.6 | +0.4% | -3.3%…+9.5% | +0.2% | -3.3%…+4.0% |
| bodies pool=0 respond-owned/1048576 | aligned | 4.518e+05 | -0.4% | -0.8%…-0.3% | -0.5% | -0.6%…-0.0% |
| bodies pool=0 respond-owned/1048576 | default | 4.504e+05 | +0.1% | -0.4%…+0.2% | +0.1% | -0.4%…+7.5% |
| bodies pool=0 respond-owned/16777216 | aligned | 3.147e+06 | +0.6% | -0.7%…+33.7% | +0.5% | -0.5%…+37.9% |
| bodies pool=0 respond-owned/16777216 | default | 3.446e+06 | -0.4% | -23.4%…+87.0% | +0.1% | -9.8%…+11.6% |
| bodies pool=0 respond-owned/65536 | aligned | 2982 | +0.6% | -0.6%…+2.3% | +1.5% | -0.2%…+1.9% |
| bodies pool=0 respond-owned/65536 | default | 3045 | -1.9% | -3.1%…+1.0% | -0.5% | -3.7%…+1.8% |
| bodies pool=0 respond-shared/1024 | aligned | 420.8 | +0.2% | -2.9%…+3.4% | +0.8% | -1.0%…+3.9% |
| bodies pool=0 respond-shared/1024 | default | 420.1 | +0.1% | -1.8%…+3.2% | -0.5% | -2.2%…+1.4% |
| bodies pool=0 respond-shared/1048576 | aligned | 3.287e+04 | -0.7% | -1.1%…+0.6% | +0.6% | -1.2%…+3.4% |
| bodies pool=0 respond-shared/1048576 | default | 3.299e+04 | +0.0% | -1.6%…+2.0% | +0.8% | -0.5%…+2.1% |
| bodies pool=0 respond-shared/16777216 | aligned | 8.183e+05 | -0.5% | -1.2%…+1.7% | -0.7% | -2.6%…+0.9% |
| bodies pool=0 respond-shared/16777216 | default | 8.039e+05 | -0.2% | -0.9%…+0.2% | +0.3% | -1.0%…+1.9% |
| bodies pool=0 respond-shared/65536 | aligned | 1958 | -2.3% | -3.2%…-0.7% | -1.7% | -3.5%…+1.1% |
| bodies pool=0 respond-shared/65536 | default | 1937 | +0.1% | -5.5%…+1.1% | -0.3% | -5.7%…+1.1% |
| bodies pool=0 respond-static/1024 | aligned | 420.6 | -0.2% | -3.8%…+3.0% | +1.8% | -4.5%…+3.7% |
| bodies pool=0 respond-static/1024 | default | 427 | -0.9% | -5.1%…+0.7% | -1.7% | -4.6%…+0.3% |
| bodies pool=0 respond-static/1048576 | aligned | 3.328e+04 | -1.5% | -2.5%…+1.1% | -0.6% | -4.5%…+0.8% |
| bodies pool=0 respond-static/1048576 | default | 3.358e+04 | -2.4% | -4.9%…+0.3% | -0.1% | -4.2%…+0.9% |
| bodies pool=0 respond-static/16777216 | aligned | 8.12e+05 | -0.1% | -1.6%…+0.9% | -0.0% | -1.1%…+0.9% |
| bodies pool=0 respond-static/16777216 | default | 7.992e+05 | +0.1% | -0.8%…+1.1% | +0.5% | -0.0%…+1.5% |
| bodies pool=0 respond-static/65536 | aligned | 1908 | -0.5% | -3.7%…+1.1% | +0.4% | -3.6%…+1.3% |
| bodies pool=0 respond-static/65536 | default | 1885 | +1.7% | -5.6%…+7.9% | +0.7% | -4.7%…+4.2% |
| bodies pool=0 small-chunked-each/1024 | aligned | 650.8 | +0.8% | -4.0%…+1.8% | -0.3% | -4.1%…+1.7% |
| bodies pool=0 small-chunked-each/1024 | default | 654.1 | -0.7% | -1.3%…+0.5% | -0.4% | -2.4%…+0.4% |
| bodies pool=0 small-chunked-kept/1024 | aligned | 594.6 | +1.3% | -0.8%…+1.6% | +1.4% | -1.3%…+1.6% |
| bodies pool=0 small-chunked-kept/1024 | default | 598.8 | +0.1% | -2.3%…+1.7% | +1.2% | -1.9%…+3.3% |
| bodies pool=0 small-length-each/1024 | aligned | 526.4 | -1.4% | -6.0%…+0.4% | -0.8% | -5.5%…+1.9% |
| bodies pool=0 small-length-each/1024 | default | 522.7 | +0.2% | -2.7%…+1.8% | -0.7% | -2.6%…+3.8% |
| bodies pool=0 small-length-kept/1024 | aligned | 480.4 | -2.2% | -3.3%…+2.9% | -0.2% | -2.0%…+0.7% |
| bodies pool=0 small-length-kept/1024 | default | 471.2 | -0.6% | -0.8%…+0.4% | +0.4% | -0.7%…+1.1% |
| bodies pool=1 channel-1024/1024 | aligned | 1.634e+07 | +0.9% | +0.3%…+11.5% | +1.0% | -0.2%…+1.6% |
| bodies pool=1 channel-1024/1024 | default | 1.626e+07 | +0.9% | +0.3%…+1.2% | +0.0% | -0.4%…+5.8% |
| bodies pool=1 channel-16384/16384 | aligned | 4.211e+06 | +1.1% | -4.9%…+5.4% | -0.2% | -5.6%…+1.8% |
| bodies pool=1 channel-16384/16384 | default | 4.183e+06 | -0.2% | -1.4%…+1.0% | -1.1% | -2.1%…+0.3% |
| bodies pool=1 channel-4096/4096 | aligned | 7.527e+06 | +2.4% | -1.5%…+5.3% | +1.4% | -1.2%…+2.0% |
| bodies pool=1 channel-4096/4096 | default | 7.722e+06 | -2.4% | -3.4%…+5.1% | -1.4% | -4.3%…+3.8% |
| bodies pool=1 channel-64/64 | aligned | 1.925e+08 | +0.7% | +0.2%…+1.4% | -0.4% | -1.9%…+0.4% |
| bodies pool=1 channel-64/64 | default | 1.897e+08 | +0.5% | -1.0%…+1.5% | +0.6% | -1.6%…+1.2% |
| bodies pool=1 channel-8192/8192 | aligned | 5.159e+06 | -0.7% | -6.1%…+0.8% | -1.6% | -4.6%…-0.4% |
| bodies pool=1 channel-8192/8192 | default | 5.14e+06 | -1.5% | -3.6%…+3.8% | -2.7% | -4.2%…-1.0% |
| bodies pool=1 forward-chunked-8k/0 | aligned | 6.956e+06 | -0.7% | -1.7%…+1.3% | +0.6% | -1.7%…+1.2% |
| bodies pool=1 forward-chunked-8k/0 | default | 6.98e+06 | -0.2% | -2.1%…+0.7% | -0.8% | -3.1%…+1.9% |
| bodies pool=1 forward-chunked/0 | aligned | 6.179e+06 | -0.5% | -1.8%…+0.3% | -0.2% | -0.6%…+2.1% |
| bodies pool=1 forward-chunked/0 | default | 6.134e+06 | +0.1% | -3.7%…+1.9% | -0.7% | -3.8%…+1.0% |
| bodies pool=1 forward-length/0 | aligned | 5.72e+06 | +0.5% | -1.3%…+1.5% | +0.3% | -2.0%…+0.9% |
| bodies pool=1 forward-length/0 | default | 5.701e+06 | +1.8% | -0.4%…+2.3% | +0.1% | -1.5%…+1.3% |
| bodies pool=1 read-chunked-64k/16384 | aligned | 4.134e+06 | +0.0% | -1.2%…+0.4% | -0.3% | -2.4%…+0.9% |
| bodies pool=1 read-chunked-64k/16384 | default | 4.084e+06 | +0.2% | -1.5%…+1.4% | +0.5% | -0.3%…+1.3% |
| bodies pool=1 read-chunked-64k/65536 | aligned | 3.944e+06 | +0.1% | -0.8%…+2.5% | +0.4% | +0.3%…+2.0% |
| bodies pool=1 read-chunked-64k/65536 | default | 3.952e+06 | -0.1% | -1.5%…+0.6% | +0.6% | -0.5%…+1.8% |
| bodies pool=1 read-chunked-8k/16384 | aligned | 5.032e+06 | +0.1% | -0.4%…+1.0% | -0.3% | -1.0%…+0.2% |
| bodies pool=1 read-chunked-8k/16384 | default | 5.052e+06 | -0.3% | -1.1%…+0.4% | -0.1% | -1.6%…+0.9% |
| bodies pool=1 read-chunked-8k/65536 | aligned | 5.028e+06 | -0.3% | -0.7%…+0.8% | -0.5% | -1.1%…+0.8% |
| bodies pool=1 read-chunked-8k/65536 | default | 5.067e+06 | -0.1% | -1.2%…+0.2% | -0.4% | -2.1%…+1.7% |
| bodies pool=1 read-length/16384 | aligned | 3.725e+06 | +1.0% | -0.9%…+1.1% | +1.6% | -0.3%…+2.0% |
| bodies pool=1 read-length/16384 | default | 3.744e+06 | -0.1% | -0.7%…+1.5% | +0.8% | -1.5%…+1.7% |
| bodies pool=1 read-length/65536 | aligned | 3.777e+06 | +1.3% | -0.6%…+2.9% | +1.4% | -0.0%…+2.0% |
| bodies pool=1 read-length/65536 | default | 3.816e+06 | +1.0% | -0.7%…+2.2% | +0.9% | -1.2%…+3.7% |
| bodies pool=1 respond-owned/1024 | aligned | 450 | -0.1% | -6.2%…+1.8% | +0.7% | -2.3%…+5.6% |
| bodies pool=1 respond-owned/1024 | default | 459.7 | -1.9% | -4.5%…-0.3% | -1.3% | -5.5%…+1.2% |
| bodies pool=1 respond-owned/1048576 | aligned | 4.506e+05 | -0.1% | -0.4%…+1.2% | -0.1% | -0.2%…+0.9% |
| bodies pool=1 respond-owned/1048576 | default | 4.518e+05 | -0.3% | -1.2%…+0.0% | -0.4% | -1.1%…+0.5% |
| bodies pool=1 respond-owned/16777216 | aligned | 3.11e+06 | +0.0% | -24.6%…+0.5% | +0.3% | -60.4%…+0.4% |
| bodies pool=1 respond-owned/16777216 | default | 3.196e+06 | +10.9% | -0.6%…+167.9% | +1.4% | -2.9%…+69.5% |
| bodies pool=1 respond-owned/65536 | aligned | 3002 | -0.7% | -1.1%…+0.4% | -0.3% | -2.6%…+2.6% |
| bodies pool=1 respond-owned/65536 | default | 3016 | -0.9% | -4.8%…+3.1% | -1.4% | -4.3%…+14.4% |
| bodies pool=1 respond-shared/1024 | aligned | 423.7 | -1.0% | -4.1%…+0.5% | +0.8% | -0.4%…+1.8% |
| bodies pool=1 respond-shared/1024 | default | 425.4 | -1.5% | -4.5%…+5.0% | -0.7% | -6.3%…+7.1% |
| bodies pool=1 respond-shared/1048576 | aligned | 3.326e+04 | -1.2% | -2.1%…+2.3% | +0.2% | -1.3%…+0.2% |
| bodies pool=1 respond-shared/1048576 | default | 3.314e+04 | +0.1% | -2.0%…+0.9% | +0.5% | -3.2%…+2.4% |
| bodies pool=1 respond-shared/16777216 | aligned | 8.132e+05 | -1.2% | -3.3%…+0.8% | -0.8% | -2.9%…+0.5% |
| bodies pool=1 respond-shared/16777216 | default | 8.048e+05 | -0.7% | -1.9%…+0.2% | +0.3% | -2.7%…+0.6% |
| bodies pool=1 respond-shared/65536 | aligned | 1937 | -0.9% | -1.2%…+3.8% | -0.4% | -3.1%…+0.4% |
| bodies pool=1 respond-shared/65536 | default | 1936 | +2.4% | -0.5%…+5.8% | -0.4% | -2.1%…+1.2% |
| bodies pool=1 respond-static/1024 | aligned | 415.1 | +1.9% | -0.3%…+4.5% | +2.0% | +1.6%…+3.2% |
| bodies pool=1 respond-static/1024 | default | 414.9 | +1.5% | -0.7%…+2.1% | +1.8% | +0.5%…+2.8% |
| bodies pool=1 respond-static/1048576 | aligned | 3.316e+04 | +0.7% | -2.7%…+4.5% | +2.3% | -0.6%…+4.3% |
| bodies pool=1 respond-static/1048576 | default | 3.313e+04 | +0.5% | -1.9%…+1.2% | +1.0% | +0.1%…+1.6% |
| bodies pool=1 respond-static/16777216 | aligned | 8.013e+05 | +0.2% | -1.6%…+1.3% | +0.4% | -2.2%…+2.3% |
| bodies pool=1 respond-static/16777216 | default | 8.053e+05 | -0.2% | -2.4%…+1.5% | +0.1% | -2.5%…+0.3% |
| bodies pool=1 respond-static/65536 | aligned | 1923 | -1.5% | -2.2%…-1.4% | -1.2% | -2.9%…+2.4% |
| bodies pool=1 respond-static/65536 | default | 1975 | -2.1% | -4.8%…-0.6% | -2.3% | -6.3%…+2.5% |
| bodies pool=1 small-chunked-each/1024 | aligned | 8156 | +1.9% | -4.9%…+27.2% | -1.9% | -26.9%…+29.4% |
| bodies pool=1 small-chunked-each/1024 | default | 8154 | -1.9% | -18.6%…+22.7% | -3.1% | -23.4%…+38.3% |
| bodies pool=1 small-chunked-kept/1024 | aligned | 627.7 | +0.7% | -7.0%…+3.3% | -0.8% | -8.7%…-0.1% |
| bodies pool=1 small-chunked-kept/1024 | default | 634.2 | -1.7% | -2.5%…+6.4% | -1.1% | -2.3%…+1.7% |
| bodies pool=1 small-length-each/1024 | aligned | 8161 | -4.9% | -29.7%…-0.3% | -24.8% | -28.5%…-1.3% |
| bodies pool=1 small-length-each/1024 | default | 6109 | -0.5% | -21.4%…+3.4% | +2.4% | -23.4%…+29.1% |
| bodies pool=1 small-length-kept/1024 | aligned | 508.5 | -1.3% | -3.5%…-0.6% | -2.6% | -3.4%…+2.4% |
| bodies pool=1 small-length-kept/1024 | default | 512.8 | -2.6% | -4.9%…-0.2% | -2.5% | -4.1%…-1.3% |

## session

| case | build | main | branch | branch range | release | release range |
| --- | --- | --- | --- | --- | --- | --- |
| session binary-kept/1024 | aligned | 124.9 | -1.0% | -1.4%…+0.3% | +0.5% | -0.4%…+3.8% |
| session binary-kept/1024 | default | 125.8 | +1.2% | +0.6%…+4.7% | +0.4% | -1.1%…+0.8% |
| session binary-kept/1048576 | aligned | 1.179e+05 | -0.3% | -2.5%…-0.2% | -0.8% | -3.7%…+1.3% |
| session binary-kept/1048576 | default | 1.194e+05 | -0.3% | -1.6%…+0.0% | -0.6% | -0.8%…-0.1% |
| session binary-kept/125 | aligned | 45.14 | -0.9% | -1.5%…+2.8% | +0.9% | -1.4%…+3.5% |
| session binary-kept/125 | default | 46.3 | +1.4% | +0.5%…+2.8% | -1.6% | -2.0%…-0.6% |
| session binary-kept/16 | aligned | 31.05 | +0.3% | -1.1%…+1.8% | +0.9% | -0.9%…+1.5% |
| session binary-kept/16 | default | 31.36 | +4.2% | +2.2%…+7.8% | -0.1% | -3.2%…+1.5% |
| session binary-kept/16384 | aligned | 1762 | +0.4% | -3.0%…+2.5% | +0.1% | -1.0%…+2.4% |
| session binary-kept/16384 | default | 1797 | -0.4% | -1.3%…+1.1% | -0.8% | -1.8%…+0.7% |
| session binary-kept/65536 | aligned | 6812 | -0.1% | -0.6%…+0.8% | -0.5% | -1.0%…+0.4% |
| session binary-kept/65536 | default | 6822 | -0.5% | -0.9%…+1.8% | -1.3% | -1.9%…+2.7% |
| session binary/1024 | aligned | 89.37 | +0.8% | -1.2%…+1.3% | +1.1% | -1.2%…+1.7% |
| session binary/1024 | default | 91.91 | -2.8% | -4.3%…-2.0% | -4.3% | -4.6%…-1.6% |
| session binary/1048576 | aligned | 8.545e+04 | -0.2% | -1.1%…+2.4% | +0.3% | -0.5%…+2.0% |
| session binary/1048576 | default | 8.633e+04 | +0.5% | -0.4%…+2.0% | -0.3% | -0.7%…+0.5% |
| session binary/125 | aligned | 24.89 | +0.2% | -1.0%…+0.4% | -0.4% | -1.9%…+1.8% |
| session binary/125 | default | 26.5 | +1.5% | +0.6%…+2.8% | +1.5% | +1.2%…+2.1% |
| session binary/16 | aligned | 12.53 | +3.8% | -5.0%…+5.3% | +0.8% | -6.3%…+3.2% |
| session binary/16 | default | 13.65 | +1.4% | +0.4%…+2.2% | +1.0% | -0.5%…+1.8% |
| session binary/16384 | aligned | 1364 | +0.2% | -1.4%…+1.8% | -0.0% | -1.0%…+1.7% |
| session binary/16384 | default | 1387 | -1.1% | -4.2%…-0.2% | -0.6% | -1.6%…-0.4% |
| session binary/65536 | aligned | 4844 | -0.4% | -3.5%…+4.1% | -1.7% | -4.6%…+2.3% |
| session binary/65536 | default | 4635 | +0.3% | -0.7%…+4.3% | +0.0% | -1.6%…+4.1% |
| session fragmented-text/1024 | aligned | 152.8 | +0.1% | -0.4%…+0.5% | -0.3% | -0.9%…+1.3% |
| session fragmented-text/1024 | default | 165.2 | -0.6% | -1.7%…+0.2% | +0.8% | -1.3%…+3.5% |
| session fragmented-text/1048576 | aligned | 1.023e+05 | +0.1% | -0.4%…+0.8% | +0.5% | -0.6%…+1.4% |
| session fragmented-text/1048576 | default | 1.026e+05 | +0.7% | -0.3%…+5.2% | +1.0% | +0.8%…+2.3% |
| session fragmented-text/125 | aligned | 74.94 | -0.8% | -2.0%…-0.1% | -0.5% | -2.1%…+0.7% |
| session fragmented-text/125 | default | 81.88 | +1.9% | +1.4%…+2.4% | +6.4% | +5.3%…+6.6% |
| session fragmented-text/16 | aligned | 50.78 | +1.2% | -2.1%…+1.8% | +0.4% | -2.7%…+4.9% |
| session fragmented-text/16 | default | 61.56 | +1.8% | -0.6%…+2.6% | +1.4% | +0.4%…+2.7% |
| session fragmented-text/16384 | aligned | 1558 | -0.3% | -5.8%…+1.0% | +0.0% | -1.7%…+2.1% |
| session fragmented-text/16384 | default | 1606 | -0.9% | -2.2%…+0.8% | +0.5% | -2.5%…+3.7% |
| session fragmented-text/65536 | aligned | 6859 | +0.6% | -2.2%…+5.7% | +0.1% | -2.1%…+3.7% |
| session fragmented-text/65536 | default | 7104 | +0.0% | -1.1%…+2.9% | -2.3% | -2.5%…+2.3% |
| session fragmented/1024 | aligned | 134.3 | +0.2% | -1.9%…+3.0% | -0.9% | -2.2%…+2.2% |
| session fragmented/1024 | default | 145.8 | -4.5% | -5.4%…-4.0% | -3.6% | -4.8%…-2.6% |
| session fragmented/1048576 | aligned | 1.011e+05 | -0.9% | -1.8%…+0.8% | -0.1% | -1.4%…+0.5% |
| session fragmented/1048576 | default | 1.008e+05 | +0.2% | +0.0%…+1.5% | +0.1% | -0.3%…+1.6% |
| session fragmented/125 | aligned | 64.13 | -0.1% | -0.4%…+0.5% | +1.4% | -0.6%…+1.6% |
| session fragmented/125 | default | 71.81 | -4.5% | -5.1%…-2.8% | -4.1% | -4.8%…-3.5% |
| session fragmented/16 | aligned | 44.99 | -0.2% | -0.9%…+0.1% | +0.4% | -0.8%…+1.4% |
| session fragmented/16 | default | 55.37 | -6.1% | -6.6%…-5.6% | +0.0% | -2.9%…+0.5% |
| session fragmented/16384 | aligned | 1471 | +0.7% | -0.7%…+1.1% | +0.0% | -0.8%…+1.2% |
| session fragmented/16384 | default | 1473 | -0.7% | -2.4%…+1.9% | -0.1% | -2.7%…+0.3% |
| session fragmented/65536 | aligned | 6693 | +0.1% | -1.1%…+0.7% | -0.1% | -1.0%…+0.9% |
| session fragmented/65536 | default | 6855 | -1.1% | -2.0%…-0.6% | -1.3% | -4.5%…+1.0% |
| session text-kept/1024 | aligned | 130.5 | -0.7% | -0.8%…+0.2% | -0.5% | -2.4%…+0.5% |
| session text-kept/1024 | default | 131.4 | -0.3% | -2.1%…+1.2% | -0.1% | -1.4%…+0.2% |
| session text-kept/1048576 | aligned | 1.192e+05 | +0.5% | -0.3%…+3.0% | +0.2% | -0.4%…+0.9% |
| session text-kept/1048576 | default | 1.202e+05 | -1.3% | -3.8%…+1.2% | +0.3% | -0.8%…+2.1% |
| session text-kept/125 | aligned | 51.15 | +0.2% | -0.4%…+3.0% | +0.6% | -1.8%…+1.1% |
| session text-kept/125 | default | 51.81 | +3.7% | +1.6%…+4.7% | -0.6% | -2.3%…+0.9% |
| session text-kept/16 | aligned | 33.16 | -0.3% | -0.5%…+0.7% | +0.3% | -0.6%…+3.0% |
| session text-kept/16 | default | 32.29 | +2.4% | +0.2%…+7.2% | +1.9% | -2.7%…+4.0% |
| session text-kept/16384 | aligned | 1808 | +0.3% | -0.5%…+2.9% | +0.2% | -0.9%…+1.1% |
| session text-kept/16384 | default | 1826 | -0.2% | -0.6%…+0.8% | -0.3% | -1.4%…+0.6% |
| session text-kept/65536 | aligned | 6961 | -0.3% | -0.5%…+0.5% | +0.7% | -0.3%…+1.2% |
| session text-kept/65536 | default | 6972 | -0.0% | -0.6%…+0.4% | +0.3% | -0.9%…+1.3% |
| session text-mixed-unchecked/1024 | aligned | 88.74 | +0.7% | -0.5%…+2.6% | +0.6% | +0.5%…+2.3% |
| session text-mixed-unchecked/1024 | default | 91.85 | +0.3% | -2.6%…+0.5% | -1.0% | -3.4%…-0.4% |
| session text-mixed-unchecked/1048576 | aligned | 8.602e+04 | +0.0% | -1.2%…+0.3% | +0.2% | -0.8%…+0.8% |
| session text-mixed-unchecked/1048576 | default | 8.669e+04 | +0.4% | -0.4%…+1.0% | +0.5% | -0.4%…+1.6% |
| session text-mixed-unchecked/125 | aligned | 25.24 | -0.9% | -1.3%…+0.1% | +0.6% | -2.2%…+1.3% |
| session text-mixed-unchecked/125 | default | 27.1 | -0.1% | -0.4%…+1.8% | +1.0% | +0.5%…+2.5% |
| session text-mixed-unchecked/16 | aligned | 12.77 | +0.2% | -2.4%…+2.8% | -0.5% | -2.5%…+2.7% |
| session text-mixed-unchecked/16 | default | 13.75 | -0.9% | -1.9%…-0.4% | -2.5% | -2.8%…-0.7% |
| session text-mixed-unchecked/16384 | aligned | 1363 | -0.1% | -1.7%…+2.5% | +0.4% | -1.2%…+1.1% |
| session text-mixed-unchecked/16384 | default | 1373 | +0.2% | -1.1%…+2.4% | +0.7% | -0.4%…+1.8% |
| session text-mixed-unchecked/65536 | aligned | 4793 | -0.4% | -0.8%…+1.0% | -1.0% | -2.3%…-0.3% |
| session text-mixed-unchecked/65536 | default | 4739 | +0.4% | -1.1%…+2.2% | -1.0% | -1.2%…+1.9% |
| session text-mixed/1024 | aligned | 966.1 | +0.0% | -0.4%…+0.2% | +0.3% | -0.6%…+0.9% |
| session text-mixed/1024 | default | 885.2 | +9.0% | +9.0%…+9.7% | +23.2% | +22.5%…+24.6% |
| session text-mixed/1048576 | aligned | 9.579e+05 | +0.0% | -0.7%…+0.6% | -0.3% | -0.5%…+0.9% |
| session text-mixed/1048576 | default | 8.724e+05 | +9.6% | +9.4%…+9.8% | +24.1% | +23.9%…+24.4% |
| session text-mixed/125 | aligned | 146.9 | -0.6% | -0.9%…+0.3% | -0.3% | -0.7%…+1.1% |
| session text-mixed/125 | default | 139.3 | +7.3% | +6.7%…+7.5% | +17.1% | +16.5%…+17.9% |
| session text-mixed/16 | aligned | 29.72 | -2.4% | -3.0%…-1.3% | -2.0% | -2.7%…-0.9% |
| session text-mixed/16 | default | 31.32 | -3.6% | -3.9%…-2.0% | +2.5% | +2.1%…+3.4% |
| session text-mixed/16384 | aligned | 1.523e+04 | -0.4% | -2.6%…-0.0% | +0.4% | -2.7%…+0.5% |
| session text-mixed/16384 | default | 1.383e+04 | +9.5% | +8.9%…+10.6% | +23.4% | +23.2%…+24.5% |
| session text-mixed/65536 | aligned | 5.94e+04 | +0.3% | -0.2%…+0.9% | +0.3% | -0.2%…+0.7% |
| session text-mixed/65536 | default | 5.426e+04 | +8.8% | +7.5%…+10.2% | +23.6% | +21.9%…+25.1% |
| session text-unchecked/1024 | aligned | 90.98 | +0.0% | -0.9%…+0.8% | -1.4% | -2.3%…+2.4% |
| session text-unchecked/1024 | default | 90.4 | -0.9% | -2.8%…+1.5% | -2.6% | -4.5%…+3.7% |
| session text-unchecked/1048576 | aligned | 8.589e+04 | +0.4% | -1.2%…+1.1% | -0.1% | -0.7%…+1.8% |
| session text-unchecked/1048576 | default | 8.585e+04 | +0.5% | -3.1%…+3.4% | -0.3% | -0.6%…+0.4% |
| session text-unchecked/125 | aligned | 24.99 | -0.1% | -0.8%…+1.0% | +0.5% | -0.9%…+1.6% |
| session text-unchecked/125 | default | 26.88 | -0.2% | -0.9%…+1.0% | +0.9% | -0.0%…+2.0% |
| session text-unchecked/16 | aligned | 12.63 | -0.6% | -5.9%…+3.6% | -1.7% | -4.9%…+1.7% |
| session text-unchecked/16 | default | 13.67 | -0.4% | -1.0%…+0.5% | -1.7% | -2.2%…-1.0% |
| session text-unchecked/16384 | aligned | 1359 | -0.1% | -2.0%…+0.9% | -0.5% | -2.9%…+0.7% |
| session text-unchecked/16384 | default | 1349 | +0.5% | -0.8%…+1.2% | +0.1% | -0.7%…+0.8% |
| session text-unchecked/65536 | aligned | 4836 | -0.8% | -1.1%…+0.7% | +0.3% | -1.4%…+1.0% |
| session text-unchecked/65536 | default | 4794 | -0.3% | -3.3%…+0.2% | +0.5% | -2.8%…+1.0% |
| session text/1024 | aligned | 98.72 | -0.7% | -3.9%…-0.1% | -0.3% | -3.1%…+0.5% |
| session text/1024 | default | 97.21 | -0.3% | -2.1%…+2.5% | -0.2% | -1.1%…+5.3% |
| session text/1048576 | aligned | 8.829e+04 | +0.4% | -0.4%…+0.8% | -0.2% | -1.4%…+1.1% |
| session text/1048576 | default | 8.881e+04 | -0.5% | -3.7%…+1.1% | +0.1% | -1.9%…+1.1% |
| session text/125 | aligned | 31.49 | +1.0% | -1.5%…+2.2% | +1.3% | -1.9%…+3.0% |
| session text/125 | default | 32.2 | +3.9% | +2.6%…+5.0% | +4.5% | +3.3%…+5.6% |
| session text/16 | aligned | 14.06 | +0.3% | -0.6%…+1.5% | +0.7% | -0.6%…+1.5% |
| session text/16 | default | 15 | -2.8% | -3.6%…-2.1% | -3.0% | -4.6%…+2.0% |
| session text/16384 | aligned | 1386 | +0.4% | +0.1%…+3.7% | +0.3% | -1.5%…+3.8% |
| session text/16384 | default | 1430 | -0.1% | -2.9%…+0.5% | -0.2% | -1.9%…+1.4% |
| session text/65536 | aligned | 4884 | -0.4% | -1.4%…+3.0% | -1.2% | -2.6%…+2.0% |
| session text/65536 | default | 4937 | -1.5% | -2.9%…+3.0% | +0.1% | -5.4%…+3.5% |
allocations ('aligned', 'session binary-kept/1024', 'branch'): [1.0003]
allocations ('aligned', 'session binary-kept/1024', 'main'): [1.0003]
allocations ('aligned', 'session binary-kept/1024', 'release'): [1.0003]
allocations ('aligned', 'session binary-kept/1048576', 'branch'): [1.2818, 1.2819]
allocations ('aligned', 'session binary-kept/1048576', 'main'): [1.2818, 1.2819]
allocations ('aligned', 'session binary-kept/1048576', 'release'): [1.2818, 1.2819]
allocations ('aligned', 'session binary-kept/125', 'branch'): [1.0]
allocations ('aligned', 'session binary-kept/125', 'main'): [1.0]
allocations ('aligned', 'session binary-kept/125', 'release'): [1.0]
allocations ('aligned', 'session binary-kept/16', 'branch'): [1.0]
allocations ('aligned', 'session binary-kept/16', 'main'): [1.0]
allocations ('aligned', 'session binary-kept/16', 'release'): [1.0]
allocations ('aligned', 'session binary-kept/16384', 'branch'): [1.0044]
allocations ('aligned', 'session binary-kept/16384', 'main'): [1.0044]
allocations ('aligned', 'session binary-kept/16384', 'release'): [1.0044]
allocations ('aligned', 'session binary-kept/65536', 'branch'): [1.0176]
allocations ('aligned', 'session binary-kept/65536', 'main'): [1.0176]
allocations ('aligned', 'session binary-kept/65536', 'release'): [1.0176]
allocations ('aligned', 'session binary/1024', 'branch'): [0.0003]
allocations ('aligned', 'session binary/1024', 'main'): [0.0003]
allocations ('aligned', 'session binary/1024', 'release'): [0.0003]
allocations ('aligned', 'session binary/1048576', 'branch'): [0.2817]
allocations ('aligned', 'session binary/1048576', 'main'): [0.2817]
allocations ('aligned', 'session binary/1048576', 'release'): [0.2817]
allocations ('aligned', 'session binary/16384', 'branch'): [0.0044]
allocations ('aligned', 'session binary/16384', 'main'): [0.0044]
allocations ('aligned', 'session binary/16384', 'release'): [0.0044]
allocations ('aligned', 'session binary/65536', 'branch'): [0.0176]
allocations ('aligned', 'session binary/65536', 'main'): [0.0176]
allocations ('aligned', 'session binary/65536', 'release'): [0.0176]
allocations ('aligned', 'session fragmented-text/1024', 'branch'): [0.0003]
allocations ('aligned', 'session fragmented-text/1024', 'main'): [0.0003]
allocations ('aligned', 'session fragmented-text/1024', 'release'): [0.0003]
allocations ('aligned', 'session fragmented-text/1048576', 'branch'): [0.2818]
allocations ('aligned', 'session fragmented-text/1048576', 'main'): [0.2818]
allocations ('aligned', 'session fragmented-text/1048576', 'release'): [0.2818]
allocations ('aligned', 'session fragmented-text/16384', 'branch'): [0.0044]
allocations ('aligned', 'session fragmented-text/16384', 'main'): [0.0044]
allocations ('aligned', 'session fragmented-text/16384', 'release'): [0.0044]
allocations ('aligned', 'session fragmented-text/65536', 'branch'): [0.0176]
allocations ('aligned', 'session fragmented-text/65536', 'main'): [0.0176]
allocations ('aligned', 'session fragmented-text/65536', 'release'): [0.0176]
allocations ('aligned', 'session fragmented/1024', 'branch'): [0.0003]
allocations ('aligned', 'session fragmented/1024', 'main'): [0.0003]
allocations ('aligned', 'session fragmented/1024', 'release'): [0.0003]
allocations ('aligned', 'session fragmented/1048576', 'branch'): [0.2817, 0.2818]
allocations ('aligned', 'session fragmented/1048576', 'main'): [0.2817, 0.2818]
allocations ('aligned', 'session fragmented/1048576', 'release'): [0.2817, 0.2818]
allocations ('aligned', 'session fragmented/16384', 'branch'): [0.0044]
allocations ('aligned', 'session fragmented/16384', 'main'): [0.0044]
allocations ('aligned', 'session fragmented/16384', 'release'): [0.0044]
allocations ('aligned', 'session fragmented/65536', 'branch'): [0.0176]
allocations ('aligned', 'session fragmented/65536', 'main'): [0.0176]
allocations ('aligned', 'session fragmented/65536', 'release'): [0.0176]
allocations ('aligned', 'session text-kept/1024', 'branch'): [1.0003]
allocations ('aligned', 'session text-kept/1024', 'main'): [1.0003]
allocations ('aligned', 'session text-kept/1024', 'release'): [1.0003]
allocations ('aligned', 'session text-kept/1048576', 'branch'): [1.2818, 1.2819]
allocations ('aligned', 'session text-kept/1048576', 'main'): [1.2818, 1.2819]
allocations ('aligned', 'session text-kept/1048576', 'release'): [1.2818, 1.2819]
allocations ('aligned', 'session text-kept/125', 'branch'): [1.0]
allocations ('aligned', 'session text-kept/125', 'main'): [1.0]
allocations ('aligned', 'session text-kept/125', 'release'): [1.0]
allocations ('aligned', 'session text-kept/16', 'branch'): [1.0]
allocations ('aligned', 'session text-kept/16', 'main'): [1.0]
allocations ('aligned', 'session text-kept/16', 'release'): [1.0]
allocations ('aligned', 'session text-kept/16384', 'branch'): [1.0044]
allocations ('aligned', 'session text-kept/16384', 'main'): [1.0044]
allocations ('aligned', 'session text-kept/16384', 'release'): [1.0044]
allocations ('aligned', 'session text-kept/65536', 'branch'): [1.0176]
allocations ('aligned', 'session text-kept/65536', 'main'): [1.0176]
allocations ('aligned', 'session text-kept/65536', 'release'): [1.0176]
allocations ('aligned', 'session text-mixed-unchecked/1024', 'branch'): [0.0003]
allocations ('aligned', 'session text-mixed-unchecked/1024', 'main'): [0.0003]
allocations ('aligned', 'session text-mixed-unchecked/1024', 'release'): [0.0003]
allocations ('aligned', 'session text-mixed-unchecked/1048576', 'branch'): [0.2817]
allocations ('aligned', 'session text-mixed-unchecked/1048576', 'main'): [0.2817]
allocations ('aligned', 'session text-mixed-unchecked/1048576', 'release'): [0.2817]
allocations ('aligned', 'session text-mixed-unchecked/16384', 'branch'): [0.0044]
allocations ('aligned', 'session text-mixed-unchecked/16384', 'main'): [0.0044]
allocations ('aligned', 'session text-mixed-unchecked/16384', 'release'): [0.0044]
allocations ('aligned', 'session text-mixed-unchecked/65536', 'branch'): [0.0176]
allocations ('aligned', 'session text-mixed-unchecked/65536', 'main'): [0.0176]
allocations ('aligned', 'session text-mixed-unchecked/65536', 'release'): [0.0176]
allocations ('aligned', 'session text-mixed/1024', 'branch'): [0.0003]
allocations ('aligned', 'session text-mixed/1024', 'main'): [0.0003]
allocations ('aligned', 'session text-mixed/1024', 'release'): [0.0003]
allocations ('aligned', 'session text-mixed/1048576', 'branch'): [0.286]
allocations ('aligned', 'session text-mixed/1048576', 'main'): [0.286]
allocations ('aligned', 'session text-mixed/1048576', 'release'): [0.286]
allocations ('aligned', 'session text-mixed/16384', 'branch'): [0.0045]
allocations ('aligned', 'session text-mixed/16384', 'main'): [0.0045]
allocations ('aligned', 'session text-mixed/16384', 'release'): [0.0045]
allocations ('aligned', 'session text-mixed/65536', 'branch'): [0.0178]
allocations ('aligned', 'session text-mixed/65536', 'main'): [0.0178]
allocations ('aligned', 'session text-mixed/65536', 'release'): [0.0178]
allocations ('aligned', 'session text-unchecked/1024', 'branch'): [0.0003]
allocations ('aligned', 'session text-unchecked/1024', 'main'): [0.0003]
allocations ('aligned', 'session text-unchecked/1024', 'release'): [0.0003]
allocations ('aligned', 'session text-unchecked/1048576', 'branch'): [0.2817]
allocations ('aligned', 'session text-unchecked/1048576', 'main'): [0.2817]
allocations ('aligned', 'session text-unchecked/1048576', 'release'): [0.2817]
allocations ('aligned', 'session text-unchecked/16384', 'branch'): [0.0044]
allocations ('aligned', 'session text-unchecked/16384', 'main'): [0.0044]
allocations ('aligned', 'session text-unchecked/16384', 'release'): [0.0044]
allocations ('aligned', 'session text-unchecked/65536', 'branch'): [0.0176]
allocations ('aligned', 'session text-unchecked/65536', 'main'): [0.0176]
allocations ('aligned', 'session text-unchecked/65536', 'release'): [0.0176]
allocations ('aligned', 'session text/1024', 'branch'): [0.0003]
allocations ('aligned', 'session text/1024', 'main'): [0.0003]
allocations ('aligned', 'session text/1024', 'release'): [0.0003]
allocations ('aligned', 'session text/1048576', 'branch'): [0.2817]
allocations ('aligned', 'session text/1048576', 'main'): [0.2817]
allocations ('aligned', 'session text/1048576', 'release'): [0.2817]
allocations ('aligned', 'session text/16384', 'branch'): [0.0044]
allocations ('aligned', 'session text/16384', 'main'): [0.0044]
allocations ('aligned', 'session text/16384', 'release'): [0.0044]
allocations ('aligned', 'session text/65536', 'branch'): [0.0176]
allocations ('aligned', 'session text/65536', 'main'): [0.0176]
allocations ('aligned', 'session text/65536', 'release'): [0.0176]
allocations ('default', 'session binary-kept/1024', 'branch'): [1.0003]
allocations ('default', 'session binary-kept/1024', 'main'): [1.0003]
allocations ('default', 'session binary-kept/1024', 'release'): [1.0003]
allocations ('default', 'session binary-kept/1048576', 'branch'): [1.2818, 1.2819]
allocations ('default', 'session binary-kept/1048576', 'main'): [1.2818]
allocations ('default', 'session binary-kept/1048576', 'release'): [1.2818]
allocations ('default', 'session binary-kept/125', 'branch'): [1.0]
allocations ('default', 'session binary-kept/125', 'main'): [1.0]
allocations ('default', 'session binary-kept/125', 'release'): [1.0]
allocations ('default', 'session binary-kept/16', 'branch'): [1.0]
allocations ('default', 'session binary-kept/16', 'main'): [1.0]
allocations ('default', 'session binary-kept/16', 'release'): [1.0]
allocations ('default', 'session binary-kept/16384', 'branch'): [1.0044]
allocations ('default', 'session binary-kept/16384', 'main'): [1.0044]
allocations ('default', 'session binary-kept/16384', 'release'): [1.0044]
allocations ('default', 'session binary-kept/65536', 'branch'): [1.0176]
allocations ('default', 'session binary-kept/65536', 'main'): [1.0176]
allocations ('default', 'session binary-kept/65536', 'release'): [1.0176]
allocations ('default', 'session binary/1024', 'branch'): [0.0003]
allocations ('default', 'session binary/1024', 'main'): [0.0003]
allocations ('default', 'session binary/1024', 'release'): [0.0003]
allocations ('default', 'session binary/1048576', 'branch'): [0.2817]
allocations ('default', 'session binary/1048576', 'main'): [0.2817]
allocations ('default', 'session binary/1048576', 'release'): [0.2817]
allocations ('default', 'session binary/16384', 'branch'): [0.0044]
allocations ('default', 'session binary/16384', 'main'): [0.0044]
allocations ('default', 'session binary/16384', 'release'): [0.0044]
allocations ('default', 'session binary/65536', 'branch'): [0.0176]
allocations ('default', 'session binary/65536', 'main'): [0.0176]
allocations ('default', 'session binary/65536', 'release'): [0.0176]
allocations ('default', 'session fragmented-text/1024', 'branch'): [0.0003]
allocations ('default', 'session fragmented-text/1024', 'main'): [0.0003]
allocations ('default', 'session fragmented-text/1024', 'release'): [0.0003]
allocations ('default', 'session fragmented-text/1048576', 'branch'): [0.2817, 0.2818]
allocations ('default', 'session fragmented-text/1048576', 'main'): [0.2817, 0.2818]
allocations ('default', 'session fragmented-text/1048576', 'release'): [0.2818]
allocations ('default', 'session fragmented-text/16384', 'branch'): [0.0044]
allocations ('default', 'session fragmented-text/16384', 'main'): [0.0044]
allocations ('default', 'session fragmented-text/16384', 'release'): [0.0044]
allocations ('default', 'session fragmented-text/65536', 'branch'): [0.0176]
allocations ('default', 'session fragmented-text/65536', 'main'): [0.0176]
allocations ('default', 'session fragmented-text/65536', 'release'): [0.0176]
allocations ('default', 'session fragmented/1024', 'branch'): [0.0003]
allocations ('default', 'session fragmented/1024', 'main'): [0.0003]
allocations ('default', 'session fragmented/1024', 'release'): [0.0003]
allocations ('default', 'session fragmented/1048576', 'branch'): [0.2817, 0.2818]
allocations ('default', 'session fragmented/1048576', 'main'): [0.2817, 0.2818]
allocations ('default', 'session fragmented/1048576', 'release'): [0.2817, 0.2818]
allocations ('default', 'session fragmented/16384', 'branch'): [0.0044]
allocations ('default', 'session fragmented/16384', 'main'): [0.0044]
allocations ('default', 'session fragmented/16384', 'release'): [0.0044]
allocations ('default', 'session fragmented/65536', 'branch'): [0.0176]
allocations ('default', 'session fragmented/65536', 'main'): [0.0176]
allocations ('default', 'session fragmented/65536', 'release'): [0.0176]
allocations ('default', 'session text-kept/1024', 'branch'): [1.0003]
allocations ('default', 'session text-kept/1024', 'main'): [1.0003]
allocations ('default', 'session text-kept/1024', 'release'): [1.0003]
allocations ('default', 'session text-kept/1048576', 'branch'): [1.2818, 1.2819]
allocations ('default', 'session text-kept/1048576', 'main'): [1.2818, 1.2819]
allocations ('default', 'session text-kept/1048576', 'release'): [1.2818, 1.2819]
allocations ('default', 'session text-kept/125', 'branch'): [1.0]
allocations ('default', 'session text-kept/125', 'main'): [1.0]
allocations ('default', 'session text-kept/125', 'release'): [1.0]
allocations ('default', 'session text-kept/16', 'branch'): [1.0]
allocations ('default', 'session text-kept/16', 'main'): [1.0]
allocations ('default', 'session text-kept/16', 'release'): [1.0]
allocations ('default', 'session text-kept/16384', 'branch'): [1.0044]
allocations ('default', 'session text-kept/16384', 'main'): [1.0044]
allocations ('default', 'session text-kept/16384', 'release'): [1.0044]
allocations ('default', 'session text-kept/65536', 'branch'): [1.0176]
allocations ('default', 'session text-kept/65536', 'main'): [1.0176]
allocations ('default', 'session text-kept/65536', 'release'): [1.0176]
allocations ('default', 'session text-mixed-unchecked/1024', 'branch'): [0.0003]
allocations ('default', 'session text-mixed-unchecked/1024', 'main'): [0.0003]
allocations ('default', 'session text-mixed-unchecked/1024', 'release'): [0.0003]
allocations ('default', 'session text-mixed-unchecked/1048576', 'branch'): [0.2817]
allocations ('default', 'session text-mixed-unchecked/1048576', 'main'): [0.2817]
allocations ('default', 'session text-mixed-unchecked/1048576', 'release'): [0.2817]
allocations ('default', 'session text-mixed-unchecked/16384', 'branch'): [0.0044]
allocations ('default', 'session text-mixed-unchecked/16384', 'main'): [0.0044]
allocations ('default', 'session text-mixed-unchecked/16384', 'release'): [0.0044]
allocations ('default', 'session text-mixed-unchecked/65536', 'branch'): [0.0176]
allocations ('default', 'session text-mixed-unchecked/65536', 'main'): [0.0176]
allocations ('default', 'session text-mixed-unchecked/65536', 'release'): [0.0176]
allocations ('default', 'session text-mixed/1024', 'branch'): [0.0003]
allocations ('default', 'session text-mixed/1024', 'main'): [0.0003]
allocations ('default', 'session text-mixed/1024', 'release'): [0.0003]
allocations ('default', 'session text-mixed/1048576', 'branch'): [0.286]
allocations ('default', 'session text-mixed/1048576', 'main'): [0.2856]
allocations ('default', 'session text-mixed/1048576', 'release'): [0.2866]
allocations ('default', 'session text-mixed/16384', 'branch'): [0.0045]
allocations ('default', 'session text-mixed/16384', 'main'): [0.0044]
allocations ('default', 'session text-mixed/16384', 'release'): [0.0045]
allocations ('default', 'session text-mixed/65536', 'branch'): [0.0178]
allocations ('default', 'session text-mixed/65536', 'main'): [0.0177]
allocations ('default', 'session text-mixed/65536', 'release'): [0.0178]
allocations ('default', 'session text-unchecked/1024', 'branch'): [0.0003]
allocations ('default', 'session text-unchecked/1024', 'main'): [0.0003]
allocations ('default', 'session text-unchecked/1024', 'release'): [0.0003]
allocations ('default', 'session text-unchecked/1048576', 'branch'): [0.2817]
allocations ('default', 'session text-unchecked/1048576', 'main'): [0.2817]
allocations ('default', 'session text-unchecked/1048576', 'release'): [0.2817]
allocations ('default', 'session text-unchecked/16384', 'branch'): [0.0044]
allocations ('default', 'session text-unchecked/16384', 'main'): [0.0044]
allocations ('default', 'session text-unchecked/16384', 'release'): [0.0044]
allocations ('default', 'session text-unchecked/65536', 'branch'): [0.0176]
allocations ('default', 'session text-unchecked/65536', 'main'): [0.0176]
allocations ('default', 'session text-unchecked/65536', 'release'): [0.0176]
allocations ('default', 'session text/1024', 'branch'): [0.0003]
allocations ('default', 'session text/1024', 'main'): [0.0003]
allocations ('default', 'session text/1024', 'release'): [0.0003]
allocations ('default', 'session text/1048576', 'branch'): [0.2817]
allocations ('default', 'session text/1048576', 'main'): [0.2817]
allocations ('default', 'session text/1048576', 'release'): [0.2817]
allocations ('default', 'session text/16384', 'branch'): [0.0044]
allocations ('default', 'session text/16384', 'main'): [0.0044]
allocations ('default', 'session text/16384', 'release'): [0.0044]
allocations ('default', 'session text/65536', 'branch'): [0.0176]
allocations ('default', 'session text/65536', 'main'): [0.0176]
allocations ('default', 'session text/65536', 'release'): [0.0176]

## fanout

| case | build | main | branch | branch range | release | release range |
| --- | --- | --- | --- | --- | --- | --- |
| fanout adopted/1024/1 | aligned | 32.05 | +0.9% | +0.2%…+5.8% | +1.7% | +1.0%…+6.2% |
| fanout adopted/1024/1 | default | 32.33 | +1.3% | -0.4%…+3.0% | +1.3% | +0.2%…+4.3% |
| fanout adopted/1024/16 | aligned | 37 | +4.3% | +3.3%…+13.2% | +5.1% | +2.8%…+6.7% |
| fanout adopted/1024/16 | default | 38.77 | +1.0% | -9.9%…+7.0% | +1.2% | -7.6%…+11.1% |
| fanout adopted/1024/256 | aligned | 52.34 | +3.5% | +1.5%…+4.8% | +2.2% | +1.1%…+4.8% |
| fanout adopted/1024/256 | default | 54.02 | +0.1% | -0.5%…+1.1% | +0.6% | +0.1%…+1.0% |
| fanout adopted/1048576/1 | aligned | 37.64 | -0.5% | -1.2%…+0.7% | +0.1% | -1.1%…+0.3% |
| fanout adopted/1048576/1 | default | 37.15 | -2.5% | -3.8%…-1.4% | -2.4% | -5.2%…+0.5% |
| fanout adopted/1048576/16 | aligned | 33.68 | -0.3% | -1.3%…-0.2% | -0.1% | -1.2%…+0.8% |
| fanout adopted/1048576/16 | default | 33.65 | -3.4% | -6.2%…-1.4% | -4.1% | -6.2%…-2.0% |
| fanout adopted/1048576/256 | aligned | 33.24 | +0.0% | -1.5%…+0.2% | -0.1% | -1.0%…+4.4% |
| fanout adopted/1048576/256 | default | 33.11 | -3.5% | -5.5%…-1.2% | -3.6% | -6.4%…-2.6% |
| fanout adopted/125/1 | aligned | 27.62 | +0.0% | -1.9%…+2.2% | +3.9% | +2.7%…+4.5% |
| fanout adopted/125/1 | default | 27.78 | +0.0% | -3.0%…+7.0% | +1.9% | -1.1%…+6.4% |
| fanout adopted/125/16 | aligned | 23.66 | +1.3% | -1.4%…+5.4% | +3.7% | -3.2%…+7.6% |
| fanout adopted/125/16 | default | 24.24 | +2.8% | -1.0%…+5.5% | +2.9% | +1.9%…+4.3% |
| fanout adopted/125/256 | aligned | 23.68 | +2.2% | +0.3%…+3.0% | +4.7% | +2.5%…+5.5% |
| fanout adopted/125/256 | default | 24.01 | +4.2% | +0.6%…+4.9% | +2.8% | +0.6%…+6.9% |
| fanout adopted/16/1 | aligned | 22.18 | -0.3% | -4.5%…+2.4% | +3.1% | -1.6%…+4.3% |
| fanout adopted/16/1 | default | 23.69 | +6.9% | +6.6%…+10.3% | +1.7% | +1.0%…+4.3% |
| fanout adopted/16/16 | aligned | 18.17 | +1.1% | -2.5%…+4.3% | +4.7% | +4.0%…+6.6% |
| fanout adopted/16/16 | default | 20.01 | +1.8% | +0.5%…+4.9% | +0.0% | -0.9%…+2.9% |
| fanout adopted/16/256 | aligned | 19.5 | +0.5% | -0.8%…+2.8% | +5.4% | +3.1%…+6.6% |
| fanout adopted/16/256 | default | 19.6 | +0.8% | -0.6%…+1.1% | +1.8% | +0.9%…+4.5% |
| fanout adopted/16384/1 | aligned | 36.57 | -0.4% | -4.5%…+0.3% | +1.5% | -2.6%…+2.1% |
| fanout adopted/16384/1 | default | 36.12 | -2.0% | -4.6%…-0.4% | -1.2% | -2.5%…-0.6% |
| fanout adopted/16384/16 | aligned | 32.53 | +0.4% | -1.4%…+1.0% | +1.0% | -0.8%…+1.8% |
| fanout adopted/16384/16 | default | 32.2 | -2.5% | -3.2%…-2.1% | -1.4% | -2.4%…+1.3% |
| fanout adopted/16384/256 | aligned | 32.35 | +1.0% | +0.6%…+1.2% | +2.2% | +1.2%…+3.0% |
| fanout adopted/16384/256 | default | 32 | -2.7% | -4.4%…-0.5% | -0.1% | -2.7%…+1.9% |
| fanout adopted/2049/1 | aligned | 36.44 | -0.2% | -2.0%…+1.2% | +1.1% | +0.6%…+2.1% |
| fanout adopted/2049/1 | default | 36.03 | -1.9% | -2.9%…+1.4% | -0.6% | -1.7%…+1.1% |
| fanout adopted/2049/16 | aligned | 32.9 | +0.5% | -2.3%…+0.6% | +1.0% | -1.0%…+2.2% |
| fanout adopted/2049/16 | default | 32.6 | -2.7% | -6.0%…-2.2% | -2.2% | -5.3%…-1.6% |
| fanout adopted/2049/256 | aligned | 32.89 | +0.3% | -1.6%…+0.6% | +0.6% | -0.0%…+2.2% |
| fanout adopted/2049/256 | default | 32.23 | -1.6% | -3.8%…+2.1% | -1.6% | -2.4%…-0.3% |
| fanout adopted/2050/1 | aligned | 36.51 | -0.5% | -1.3%…+1.1% | +1.0% | +0.7%…+2.6% |
| fanout adopted/2050/1 | default | 36.05 | -1.7% | -3.0%…-1.6% | -1.1% | -2.2%…+1.9% |
| fanout adopted/2050/16 | aligned | 32.78 | +0.7% | -3.3%…+1.5% | +1.6% | -3.7%…+1.7% |
| fanout adopted/2050/16 | default | 32.61 | -1.3% | -4.6%…-0.1% | -1.8% | -2.3%…-0.8% |
| fanout adopted/2050/256 | aligned | 32.64 | +0.2% | -0.8%…+1.1% | +1.0% | +0.5%…+1.5% |
| fanout adopted/2050/256 | default | 32.03 | -1.9% | -4.0%…-1.4% | -2.0% | -3.1%…-1.2% |
| fanout adopted/65536/1 | aligned | 37.37 | +0.0% | -1.7%…+2.0% | +0.1% | -1.3%…+1.5% |
| fanout adopted/65536/1 | default | 37.03 | -2.0% | -5.3%…-1.3% | -3.4% | -5.5%…-1.3% |
| fanout adopted/65536/16 | aligned | 33.29 | +0.1% | -0.7%…+1.1% | -0.5% | -1.1%…+0.3% |
| fanout adopted/65536/16 | default | 33.42 | -3.6% | -5.4%…-1.7% | -4.4% | -6.0%…-3.1% |
| fanout adopted/65536/256 | aligned | 33.21 | -0.5% | -4.0%…+0.6% | +0.2% | -4.5%…+7.4% |
| fanout adopted/65536/256 | default | 32.94 | -1.9% | -10.5%…-0.2% | -3.1% | -10.3%…-1.4% |
| fanout assembled/1024/1 | aligned | 32.44 | +0.3% | -0.1%…+1.5% | +1.0% | +0.4%…+5.5% |
| fanout assembled/1024/1 | default | 32.33 | +1.6% | -0.8%…+4.0% | +1.4% | -0.5%…+1.9% |
| fanout assembled/1024/16 | aligned | 37.2 | +1.8% | -1.3%…+13.8% | +5.2% | +0.2%…+5.5% |
| fanout assembled/1024/16 | default | 38.41 | +2.2% | -0.8%…+4.4% | +1.5% | +0.2%…+2.5% |
| fanout assembled/1024/256 | aligned | 52.48 | +2.1% | +0.7%…+3.3% | +2.3% | +1.1%…+2.7% |
| fanout assembled/1024/256 | default | 53.5 | +0.5% | -0.2%…+1.9% | +0.9% | -0.6%…+1.8% |
| fanout assembled/1048576/1 | aligned | 37.76 | -0.7% | -0.9%…+13.5% | -0.6% | -1.0%…+1.7% |
| fanout assembled/1048576/1 | default | 37.37 | -3.2% | -4.8%…-2.2% | -3.1% | -3.9%…-1.8% |
| fanout assembled/1048576/16 | aligned | 33.65 | -0.4% | -5.6%…+0.9% | -0.3% | -5.0%…+0.2% |
| fanout assembled/1048576/16 | default | 33.34 | -2.8% | -3.2%…-2.1% | -3.3% | -4.9%…-2.9% |
| fanout assembled/1048576/256 | aligned | 33.39 | -0.4% | -0.7%…+2.3% | +0.2% | -0.7%…+1.7% |
| fanout assembled/1048576/256 | default | 33.02 | -3.4% | -5.1%…-3.1% | -3.7% | -4.0%…-1.1% |
| fanout assembled/125/1 | aligned | 22.7 | +0.6% | -17.0%…+1.7% | +3.9% | -10.7%…+4.4% |
| fanout assembled/125/1 | default | 24.63 | +8.0% | +5.6%…+8.9% | +3.9% | +1.1%…+7.0% |
| fanout assembled/125/16 | aligned | 22.64 | +0.4% | -2.1%…+3.7% | +3.9% | -1.8%…+5.7% |
| fanout assembled/125/16 | default | 22.63 | +0.3% | -1.6%…+4.5% | +3.4% | +0.4%…+5.5% |
| fanout assembled/125/256 | aligned | 23.69 | +3.0% | +1.8%…+5.0% | +4.4% | +3.1%…+5.8% |
| fanout assembled/125/256 | default | 23.74 | +3.5% | +1.8%…+5.7% | +4.1% | +3.7%…+8.5% |
| fanout assembled/16/1 | aligned | 22.26 | -0.6% | -0.7%…-0.2% | +4.0% | +1.5%…+4.6% |
| fanout assembled/16/1 | default | 23.63 | +7.8% | +6.3%…+10.6% | +2.9% | +0.9%…+4.6% |
| fanout assembled/16/16 | aligned | 18.08 | +3.2% | -2.8%…+3.7% | +4.4% | +1.9%…+9.6% |
| fanout assembled/16/16 | default | 20.07 | +1.0% | +0.4%…+5.1% | -0.3% | -0.7%…+1.0% |
| fanout assembled/16/256 | aligned | 19.7 | +0.2% | -4.0%…+1.8% | +3.6% | -0.7%…+6.7% |
| fanout assembled/16/256 | default | 19.62 | +0.3% | -0.1%…+2.6% | +4.2% | +1.8%…+9.2% |
| fanout assembled/16384/1 | aligned | 36.45 | +0.5% | +0.0%…+0.8% | +1.0% | -0.2%…+1.3% |
| fanout assembled/16384/1 | default | 36.44 | -2.7% | -4.2%…-1.5% | -1.9% | -3.8%…+2.1% |
| fanout assembled/16384/16 | aligned | 32.72 | +0.4% | -2.2%…+0.8% | +1.0% | -2.8%…+1.3% |
| fanout assembled/16384/16 | default | 32.31 | -3.1% | -4.1%…-2.7% | -2.8% | -4.4%…-1.5% |
| fanout assembled/16384/256 | aligned | 32.49 | +0.5% | -0.7%…+0.8% | +1.5% | +0.6%…+2.2% |
| fanout assembled/16384/256 | default | 31.95 | -1.9% | -3.0%…-0.8% | -1.4% | -2.1%…-0.3% |
| fanout assembled/2049/1 | aligned | 36.65 | -0.7% | -2.0%…+3.3% | +1.3% | +0.5%…+2.5% |
| fanout assembled/2049/1 | default | 37.1 | -3.5% | -10.6%…-0.6% | -3.9% | -9.8%…-2.2% |
| fanout assembled/2049/16 | aligned | 32.95 | +0.4% | -0.6%…+1.2% | +1.0% | +0.4%…+3.5% |
| fanout assembled/2049/16 | default | 32.58 | -2.4% | -2.7%…-0.4% | -2.1% | -2.4%…-1.3% |
| fanout assembled/2049/256 | aligned | 32.75 | -0.6% | -1.4%…+3.2% | +1.0% | -0.0%…+1.2% |
| fanout assembled/2049/256 | default | 32.26 | -2.3% | -3.0%…+0.8% | -1.4% | -2.0%…+1.3% |
| fanout assembled/2050/1 | aligned | 36.67 | -1.1% | -1.3%…+0.1% | +1.3% | -0.2%…+2.7% |
| fanout assembled/2050/1 | default | 36.43 | -2.8% | -4.4%…-0.8% | -2.3% | -3.9%…-1.5% |
| fanout assembled/2050/16 | aligned | 33.14 | -0.3% | -3.7%…+1.1% | +0.3% | -3.2%…+0.7% |
| fanout assembled/2050/16 | default | 32.53 | -2.4% | -4.2%…-1.1% | -1.5% | -3.3%…-0.4% |
| fanout assembled/2050/256 | aligned | 32.54 | +0.3% | -1.5%…+0.6% | +1.4% | +0.2%…+2.6% |
| fanout assembled/2050/256 | default | 32.18 | -2.4% | -4.2%…+0.2% | -2.3% | -2.6%…-0.6% |
| fanout assembled/65536/1 | aligned | 37.53 | -0.8% | -3.2%…+0.2% | -0.3% | -4.1%…+6.8% |
| fanout assembled/65536/1 | default | 37.02 | -3.2% | -5.1%…-2.0% | -3.4% | -4.5%…-3.1% |
| fanout assembled/65536/16 | aligned | 33.28 | -0.5% | -1.8%…+1.6% | -0.3% | -0.6%…+2.6% |
| fanout assembled/65536/16 | default | 33.02 | -3.9% | -5.0%…-3.4% | -3.6% | -5.0%…-3.1% |
| fanout assembled/65536/256 | aligned | 33.23 | +0.4% | -0.3%…+1.1% | +0.4% | -0.5%…+1.9% |
| fanout assembled/65536/256 | default | 32.86 | -3.2% | -3.7%…-0.2% | -3.9% | -4.2%…-2.0% |
| fanout built/1024/1 | aligned | 32.04 | +1.9% | +0.9%…+4.2% | +1.7% | +1.3%…+1.7% |
| fanout built/1024/1 | default | 32.15 | +1.1% | +0.4%…+2.0% | +1.6% | +1.1%…+2.2% |
| fanout built/1024/16 | aligned | 37.17 | +4.1% | +1.8%…+7.3% | +4.5% | +3.4%…+7.2% |
| fanout built/1024/16 | default | 38.67 | +0.6% | -5.8%…+2.8% | +1.5% | -2.6%…+1.8% |
| fanout built/1024/256 | aligned | 52.65 | +2.6% | +2.0%…+3.6% | +2.1% | +1.7%…+3.4% |
| fanout built/1024/256 | default | 53.88 | +0.3% | -0.4%…+1.4% | -0.1% | -1.1%…+1.7% |
| fanout built/1048576/1 | aligned | 37.81 | +0.3% | -0.2%…+1.8% | +0.8% | +0.3%…+3.3% |
| fanout built/1048576/1 | default | 35.61 | +1.4% | -2.9%…+2.0% | +1.5% | -1.0%…+2.8% |
| fanout built/1048576/16 | aligned | 34.37 | -0.6% | -1.8%…+9.4% | -0.8% | -1.1%…+2.5% |
| fanout built/1048576/16 | default | 31.85 | +1.9% | -1.8%…+3.6% | +1.6% | -1.2%…+8.7% |
| fanout built/1048576/256 | aligned | 33.79 | -0.6% | -1.3%…+1.8% | -0.6% | -0.9%…+9.1% |
| fanout built/1048576/256 | default | 31.37 | +1.6% | +1.1%…+2.7% | +1.9% | +1.3%…+2.9% |
| fanout built/125/1 | aligned | 22.65 | +0.8% | -0.5%…+0.8% | +4.8% | +3.5%…+5.3% |
| fanout built/125/1 | default | 24.69 | +7.2% | +6.0%…+10.1% | +3.8% | +2.8%…+5.0% |
| fanout built/125/16 | aligned | 23.91 | +2.7% | -4.0%…+3.8% | +4.9% | +1.7%…+6.8% |
| fanout built/125/16 | default | 23.62 | -2.3% | -3.4%…+5.3% | +7.6% | +4.9%…+10.2% |
| fanout built/125/256 | aligned | 23.78 | +2.2% | +1.0%…+3.1% | +4.4% | +3.1%…+7.5% |
| fanout built/125/256 | default | 23.9 | +1.9% | +1.7%…+7.0% | +3.6% | +2.3%…+6.5% |
| fanout built/16/1 | aligned | 22.46 | +0.0% | -0.7%…+2.2% | +3.9% | +1.2%…+4.7% |
| fanout built/16/1 | default | 23.77 | +7.3% | +5.3%…+7.5% | +2.2% | +0.5%…+2.4% |
| fanout built/16/16 | aligned | 18.28 | +1.4% | +0.0%…+4.5% | +8.3% | +1.6%…+9.9% |
| fanout built/16/16 | default | 19.93 | +1.8% | +1.2%…+4.9% | +1.0% | +0.1%…+6.2% |
| fanout built/16/256 | aligned | 19.54 | +1.7% | +0.3%…+2.9% | +4.5% | +3.6%…+5.6% |
| fanout built/16/256 | default | 19.75 | +1.5% | +0.6%…+3.8% | +2.6% | +0.9%…+3.0% |
| fanout built/16384/1 | aligned | 36.99 | +0.2% | -2.3%…+0.9% | +2.0% | -0.5%…+4.4% |
| fanout built/16384/1 | default | 35.17 | +1.8% | -2.4%…+2.3% | +2.0% | -1.2%…+2.3% |
| fanout built/16384/16 | aligned | 32.54 | +0.9% | +0.2%…+4.6% | +1.6% | +1.2%…+6.4% |
| fanout built/16384/16 | default | 31 | +0.5% | -0.3%…+1.3% | +2.4% | -0.3%…+4.0% |
| fanout built/16384/256 | aligned | 32.64 | +0.6% | -0.3%…+0.9% | +1.7% | +0.3%…+3.5% |
| fanout built/16384/256 | default | 31.12 | +0.9% | -1.1%…+1.6% | +1.9% | -0.6%…+4.1% |
| fanout built/2049/1 | aligned | 36.99 | -0.7% | -1.3%…+1.3% | +1.2% | +0.5%…+3.1% |
| fanout built/2049/1 | default | 36.18 | -1.4% | -5.5%…+1.4% | -0.5% | -6.7%…+2.2% |
| fanout built/2049/16 | aligned | 32.95 | +0.8% | -1.2%…+7.6% | +1.2% | +0.8%…+1.9% |
| fanout built/2049/16 | default | 31.13 | +1.8% | -0.9%…+3.5% | +2.8% | +2.3%…+4.2% |
| fanout built/2049/256 | aligned | 32.64 | +0.8% | +0.4%…+2.8% | +1.7% | -0.1%…+3.1% |
| fanout built/2049/256 | default | 31.45 | +0.2% | -1.5%…+3.0% | +2.7% | -1.8%…+8.5% |
| fanout built/2050/1 | aligned | 36.72 | -0.4% | -1.5%…+1.2% | +2.1% | +0.2%…+10.2% |
| fanout built/2050/1 | default | 35.19 | +2.0% | +0.3%…+4.6% | +2.9% | +1.1%…+3.4% |
| fanout built/2050/16 | aligned | 32.86 | +0.7% | +0.5%…+1.9% | +2.1% | +1.1%…+2.4% |
| fanout built/2050/16 | default | 31.11 | +1.5% | -0.3%…+1.8% | +2.5% | +1.7%…+2.9% |
| fanout built/2050/256 | aligned | 32.8 | +0.4% | +0.0%…+2.9% | +1.8% | +1.2%…+4.5% |
| fanout built/2050/256 | default | 30.91 | +1.1% | -0.7%…+3.0% | +2.1% | -0.7%…+5.3% |
| fanout built/65536/1 | aligned | 37.61 | -0.3% | -1.0%…+0.9% | +0.8% | -0.4%…+2.4% |
| fanout built/65536/1 | default | 35.88 | +0.7% | -3.4%…+2.9% | +1.3% | -2.9%…+2.5% |
| fanout built/65536/16 | aligned | 33.38 | -0.1% | -1.2%…+1.0% | +0.6% | -0.0%…+0.7% |
| fanout built/65536/16 | default | 31.39 | +1.1% | +0.5%…+2.9% | +1.5% | +0.9%…+2.5% |
| fanout built/65536/256 | aligned | 33.82 | -0.1% | -3.0%…+1.9% | -1.2% | -3.2%…+0.3% |
| fanout built/65536/256 | default | 31.54 | +0.9% | -0.9%…+2.4% | +0.9% | -0.1%…+1.6% |
| fanout direct/1024/1 | aligned | 32.45 | +0.5% | -0.6%…+4.5% | +1.5% | -0.0%…+3.1% |
| fanout direct/1024/1 | default | 32.03 | +0.7% | -0.1%…+1.7% | +1.3% | +0.9%…+3.4% |
| fanout direct/1024/16 | aligned | 38.22 | -0.3% | -4.9%…+0.2% | +0.4% | -4.2%…+1.1% |
| fanout direct/1024/16 | default | 38.92 | +1.2% | -7.9%…+2.7% | +0.6% | -4.9%…+3.1% |
| fanout direct/1024/256 | aligned | 53.23 | +0.3% | -1.2%…+0.9% | -0.1% | -2.4%…+1.4% |
| fanout direct/1024/256 | default | 53.4 | +0.2% | -0.8%…+1.2% | +0.7% | -0.9%…+1.5% |
| fanout direct/1048576/1 | aligned | 4.168e+05 | -0.0% | -0.8%…+0.3% | +0.0% | -0.6%…+3.6% |
| fanout direct/1048576/1 | default | 4.172e+05 | +0.3% | -0.9%…+0.7% | -0.2% | -1.6%…+0.6% |
| fanout direct/1048576/16 | aligned | 4.208e+05 | -0.1% | -1.0%…+1.6% | +0.2% | -1.8%…+0.7% |
| fanout direct/1048576/16 | default | 4.168e+05 | +0.3% | -0.4%…+0.8% | +0.4% | -1.0%…+1.0% |
| fanout direct/1048576/256 | aligned | 4.214e+05 | -0.3% | -0.8%…+1.3% | -0.3% | -1.3%…+1.0% |
| fanout direct/1048576/256 | default | 4.207e+05 | +0.4% | +0.3%…+1.4% | +0.3% | +0.2%…+2.4% |
| fanout direct/125/1 | aligned | 27.7 | -0.5% | -1.2%…+1.0% | +3.2% | +2.4%…+3.6% |
| fanout direct/125/1 | default | 27.42 | +0.0% | -2.6%…+3.3% | +4.1% | +2.6%…+5.8% |
| fanout direct/125/16 | aligned | 23 | +5.5% | -4.1%…+7.3% | +6.7% | -1.0%…+14.0% |
| fanout direct/125/16 | default | 23.67 | +3.4% | -0.0%…+7.9% | +6.3% | +1.2%…+11.4% |
| fanout direct/125/256 | aligned | 23.74 | +1.1% | -1.5%…+3.7% | +4.3% | +1.8%…+4.5% |
| fanout direct/125/256 | default | 24.79 | -1.3% | -2.2%…+1.1% | +1.5% | -0.9%…+2.2% |
| fanout direct/16/1 | aligned | 21.92 | +1.4% | -1.5%…+2.0% | +5.7% | +1.8%…+6.8% |
| fanout direct/16/1 | default | 24.25 | -3.5% | -4.6%…+0.7% | -5.8% | -6.1%…-4.2% |
| fanout direct/16/16 | aligned | 18.33 | -0.5% | -2.4%…+1.7% | +5.2% | +3.4%…+7.3% |
| fanout direct/16/16 | default | 19.29 | -2.5% | -5.8%…-1.3% | -2.7% | -4.6%…-1.0% |
| fanout direct/16/256 | aligned | 19.51 | +1.7% | -2.9%…+5.7% | +6.2% | +3.4%…+11.2% |
| fanout direct/16/256 | default | 19.58 | -0.9% | -2.9%…+3.5% | +3.2% | +2.1%…+5.5% |
| fanout direct/16384/1 | aligned | 323.8 | +1.6% | +0.5%…+2.1% | +0.3% | -4.3%…+2.0% |
| fanout direct/16384/1 | default | 316.9 | -0.4% | -2.8%…+4.9% | +0.1% | -5.7%…+5.2% |
| fanout direct/16384/16 | aligned | 375.4 | -1.2% | -2.3%…+1.6% | -1.1% | -1.9%…+4.3% |
| fanout direct/16384/16 | default | 376.2 | -2.7% | -10.1%…+1.1% | -1.2% | -9.3%…+1.7% |
| fanout direct/16384/256 | aligned | 391.8 | -1.0% | -1.7%…+0.2% | -1.4% | -2.6%…-1.1% |
| fanout direct/16384/256 | default | 390.9 | -1.2% | -2.7%…+1.7% | +0.0% | -1.6%…+0.2% |
| fanout direct/2049/1 | aligned | 40.74 | +0.8% | -3.0%…+2.5% | +1.0% | -2.5%…+4.4% |
| fanout direct/2049/1 | default | 40.71 | +0.3% | -0.4%…+3.3% | +1.4% | -0.1%…+3.1% |
| fanout direct/2049/16 | aligned | 57.79 | +1.5% | -3.9%…+3.0% | +0.2% | -0.7%…+3.1% |
| fanout direct/2049/16 | default | 56.92 | +2.9% | +1.4%…+7.6% | +4.2% | +0.4%…+7.3% |
| fanout direct/2049/256 | aligned | 81.33 | +0.8% | +0.0%…+2.7% | +2.3% | +1.2%…+2.6% |
| fanout direct/2049/256 | default | 81.78 | +0.0% | -1.9%…+1.9% | +1.6% | -1.1%…+2.6% |
| fanout direct/2050/1 | aligned | 40.68 | +0.2% | -1.7%…+0.5% | +1.4% | -1.3%…+2.7% |
| fanout direct/2050/1 | default | 40.36 | +0.8% | -0.7%…+1.3% | +1.3% | +0.4%…+1.4% |
| fanout direct/2050/16 | aligned | 57.17 | +2.5% | -0.8%…+5.3% | +2.4% | -1.5%…+3.6% |
| fanout direct/2050/16 | default | 57 | +0.6% | -3.2%…+4.7% | +1.6% | +0.0%…+5.8% |
| fanout direct/2050/256 | aligned | 81.34 | +0.9% | +0.4%…+1.0% | +2.4% | +1.8%…+2.8% |
| fanout direct/2050/256 | default | 82.04 | +0.4% | -0.5%…+1.5% | +1.4% | +1.0%…+2.9% |
| fanout direct/65536/1 | aligned | 1600 | -2.0% | -5.7%…+27.6% | -1.8% | -5.1%…+21.4% |
| fanout direct/65536/1 | default | 1544 | -0.3% | -3.8%…+30.7% | +0.1% | -6.3%…+29.6% |
| fanout direct/65536/16 | aligned | 1733 | -0.6% | -1.1%…-0.2% | +0.3% | -0.8%…+1.4% |
| fanout direct/65536/16 | default | 1734 | -0.2% | -2.0%…+1.1% | -0.6% | -2.6%…+0.5% |
| fanout direct/65536/256 | aligned | 2884 | -0.5% | -1.0%…+1.4% | -0.6% | -1.5%…+2.1% |
| fanout direct/65536/256 | default | 2894 | -0.4% | -2.5%…+1.2% | +0.2% | -2.5%…+0.7% |
| fanout shared/1024/1 | aligned | 32.28 | +0.9% | +0.2%…+2.9% | +1.7% | +0.8%…+2.7% |
| fanout shared/1024/1 | default | 32.28 | +1.4% | +1.1%…+6.2% | +2.1% | +1.4%…+3.0% |
| fanout shared/1024/16 | aligned | 37.67 | +2.8% | -0.2%…+3.8% | +3.8% | +1.6%…+5.0% |
| fanout shared/1024/16 | default | 38.48 | -0.0% | -3.9%…+2.5% | +1.3% | -2.6%…+3.1% |
| fanout shared/1024/256 | aligned | 52.19 | +2.6% | +0.7%…+4.4% | +3.1% | +2.2%…+4.0% |
| fanout shared/1024/256 | default | 53.21 | +1.5% | +0.5%…+3.0% | +1.1% | +0.4%…+2.2% |
| fanout shared/1048576/1 | aligned | 37.6 | -0.2% | -1.3%…+0.9% | -0.8% | -2.2%…+0.0% |
| fanout shared/1048576/1 | default | 37.38 | -3.6% | -4.2%…-3.1% | -3.2% | -3.7%…-1.1% |
| fanout shared/1048576/16 | aligned | 33.86 | -0.4% | -1.5%…+0.3% | -0.1% | -0.9%…+1.2% |
| fanout shared/1048576/16 | default | 33.92 | -4.6% | -7.4%…+1.5% | -4.9% | -7.5%…-3.3% |
| fanout shared/1048576/256 | aligned | 33.44 | -0.1% | -0.8%…+1.3% | -0.9% | -1.6%…+1.0% |
| fanout shared/1048576/256 | default | 33.14 | -3.9% | -5.0%…-2.4% | -3.8% | -5.4%…-3.3% |
| fanout shared/125/1 | aligned | 27.69 | +2.0% | -9.1%…+8.5% | +3.1% | -4.6%…+4.7% |
| fanout shared/125/1 | default | 27.63 | -0.3% | -2.7%…+0.7% | +2.9% | +1.6%…+4.3% |
| fanout shared/125/16 | aligned | 23.52 | +3.8% | -1.3%…+6.1% | +7.0% | +4.5%…+9.7% |
| fanout shared/125/16 | default | 23.75 | +3.4% | +0.5%…+6.7% | +6.7% | +2.2%…+7.3% |
| fanout shared/125/256 | aligned | 24.11 | +0.5% | -2.6%…+1.8% | +2.7% | +0.7%…+4.0% |
| fanout shared/125/256 | default | 23.8 | +3.1% | -2.0%…+4.7% | +3.3% | +2.7%…+3.7% |
| fanout shared/16/1 | aligned | 22.16 | +0.3% | -0.2%…+1.3% | +3.7% | +1.9%…+3.9% |
| fanout shared/16/1 | default | 23.41 | +7.9% | +7.0%…+20.7% | +7.1% | +4.8%…+10.6% |
| fanout shared/16/16 | aligned | 18.01 | +1.7% | -0.9%…+3.4% | +4.7% | +2.0%…+6.4% |
| fanout shared/16/16 | default | 19.78 | +2.1% | +0.5%…+3.4% | +1.1% | -3.2%…+2.0% |
| fanout shared/16/256 | aligned | 19.62 | -0.1% | -0.3%…+1.5% | +3.9% | +1.7%…+5.2% |
| fanout shared/16/256 | default | 19.77 | +1.8% | -0.8%…+3.2% | +2.9% | +0.6%…+6.0% |
| fanout shared/16384/1 | aligned | 36.52 | +1.0% | -0.8%…+1.4% | +1.0% | -0.9%…+1.9% |
| fanout shared/16384/1 | default | 36.28 | -2.0% | -2.9%…-1.6% | -1.6% | -2.6%…+3.2% |
| fanout shared/16384/16 | aligned | 32.54 | +0.3% | -1.3%…+2.8% | +1.0% | +0.7%…+3.2% |
| fanout shared/16384/16 | default | 32.4 | -3.1% | -3.7%…-1.6% | -2.1% | -3.0%…-0.1% |
| fanout shared/16384/256 | aligned | 32.38 | +0.8% | -0.7%…+2.7% | +1.8% | +1.3%…+3.4% |
| fanout shared/16384/256 | default | 32.21 | -3.0% | -3.7%…-1.1% | -2.5% | -3.5%…-1.1% |
| fanout shared/2049/1 | aligned | 36.84 | -0.8% | -2.7%…+0.8% | -0.2% | -2.3%…+1.9% |
| fanout shared/2049/1 | default | 36.49 | -2.3% | -6.3%…-1.8% | -1.3% | -4.7%…-0.6% |
| fanout shared/2049/16 | aligned | 32.92 | +0.6% | -0.3%…+1.5% | +1.2% | +0.6%…+3.3% |
| fanout shared/2049/16 | default | 32.49 | -2.0% | -4.2%…-1.3% | -1.9% | -3.1%…-1.7% |
| fanout shared/2049/256 | aligned | 32.54 | +0.4% | -1.5%…+0.9% | +1.1% | -0.7%…+1.6% |
| fanout shared/2049/256 | default | 32.01 | -2.4% | -3.7%…-1.6% | -1.4% | -3.2%…-0.4% |
| fanout shared/2050/1 | aligned | 36.53 | +0.6% | -1.0%…+2.0% | +0.4% | -0.8%…+1.9% |
| fanout shared/2050/1 | default | 36.63 | -3.1% | -3.8%…-0.9% | -1.9% | -3.1%…-0.3% |
| fanout shared/2050/16 | aligned | 33.1 | -0.2% | -2.7%…+3.1% | +0.8% | -2.4%…+2.2% |
| fanout shared/2050/16 | default | 32.88 | -3.6% | -5.8%…-2.9% | -3.1% | -4.3%…+0.1% |
| fanout shared/2050/256 | aligned | 32.88 | -1.2% | -8.7%…+2.2% | +0.5% | -7.6%…+2.3% |
| fanout shared/2050/256 | default | 31.99 | -1.4% | -8.6%…-0.3% | -1.8% | -8.1%…-1.4% |
| fanout shared/65536/1 | aligned | 37.7 | -0.9% | -1.5%…+2.1% | -0.8% | -1.7%…+1.0% |
| fanout shared/65536/1 | default | 37.29 | -3.4% | -5.0%…-2.2% | -2.8% | -3.9%…-0.2% |
| fanout shared/65536/16 | aligned | 33.27 | -0.5% | -1.9%…+2.5% | -0.1% | -1.3%…+2.3% |
| fanout shared/65536/16 | default | 32.93 | -3.0% | -5.0%…-2.6% | -3.6% | -5.0%…+2.1% |
| fanout shared/65536/256 | aligned | 33.18 | +0.2% | -2.3%…+1.5% | -0.4% | -1.7%…+1.1% |
| fanout shared/65536/256 | default | 32.88 | -3.7% | -5.0%…-2.2% | -4.0% | -4.2%…-3.6% |
allocations ('aligned', 'fanout adopted/1024/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout adopted/1024/256', 'main'): [0.0001]
allocations ('aligned', 'fanout adopted/1024/256', 'release'): [0.0001]
allocations ('aligned', 'fanout assembled/1024/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout assembled/1024/256', 'main'): [0.0001]
allocations ('aligned', 'fanout assembled/1024/256', 'release'): [0.0001]
allocations ('aligned', 'fanout built/1024/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout built/1024/256', 'main'): [0.0001]
allocations ('aligned', 'fanout built/1024/256', 'release'): [0.0001]
allocations ('aligned', 'fanout direct/1024/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout direct/1024/256', 'main'): [0.0001]
allocations ('aligned', 'fanout direct/1024/256', 'release'): [0.0001]
allocations ('aligned', 'fanout direct/1048576/1', 'branch'): [2.0041]
allocations ('aligned', 'fanout direct/1048576/1', 'main'): [2.0041]
allocations ('aligned', 'fanout direct/1048576/1', 'release'): [2.0041, 2.0043]
allocations ('aligned', 'fanout direct/1048576/16', 'branch'): [2.0164]
allocations ('aligned', 'fanout direct/1048576/16', 'main'): [2.0164]
allocations ('aligned', 'fanout direct/1048576/16', 'release'): [2.0164]
allocations ('aligned', 'fanout direct/1048576/256', 'branch'): [2.2031]
allocations ('aligned', 'fanout direct/1048576/256', 'main'): [2.2031]
allocations ('aligned', 'fanout direct/1048576/256', 'release'): [2.2031]
allocations ('aligned', 'fanout direct/16384/256', 'branch'): [0.0004]
allocations ('aligned', 'fanout direct/16384/256', 'main'): [0.0004]
allocations ('aligned', 'fanout direct/16384/256', 'release'): [0.0004]
allocations ('aligned', 'fanout direct/2049/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout direct/2049/256', 'main'): [0.0001]
allocations ('aligned', 'fanout direct/2049/256', 'release'): [0.0001]
allocations ('aligned', 'fanout direct/2050/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout direct/2050/256', 'main'): [0.0001]
allocations ('aligned', 'fanout direct/2050/256', 'release'): [0.0001]
allocations ('aligned', 'fanout direct/65536/1', 'branch'): [2.0]
allocations ('aligned', 'fanout direct/65536/1', 'main'): [2.0]
allocations ('aligned', 'fanout direct/65536/1', 'release'): [2.0]
allocations ('aligned', 'fanout direct/65536/16', 'branch'): [2.0001]
allocations ('aligned', 'fanout direct/65536/16', 'main'): [2.0001]
allocations ('aligned', 'fanout direct/65536/16', 'release'): [2.0001]
allocations ('aligned', 'fanout direct/65536/256', 'branch'): [2.0015]
allocations ('aligned', 'fanout direct/65536/256', 'main'): [2.0015]
allocations ('aligned', 'fanout direct/65536/256', 'release'): [2.0015]
allocations ('aligned', 'fanout shared/1024/256', 'branch'): [0.0001]
allocations ('aligned', 'fanout shared/1024/256', 'main'): [0.0001]
allocations ('aligned', 'fanout shared/1024/256', 'release'): [0.0001]
allocations ('default', 'fanout adopted/1024/256', 'branch'): [0.0001]
allocations ('default', 'fanout adopted/1024/256', 'main'): [0.0001]
allocations ('default', 'fanout adopted/1024/256', 'release'): [0.0001]
allocations ('default', 'fanout assembled/1024/256', 'branch'): [0.0001]
allocations ('default', 'fanout assembled/1024/256', 'main'): [0.0001]
allocations ('default', 'fanout assembled/1024/256', 'release'): [0.0001]
allocations ('default', 'fanout built/1024/256', 'branch'): [0.0001]
allocations ('default', 'fanout built/1024/256', 'main'): [0.0001]
allocations ('default', 'fanout built/1024/256', 'release'): [0.0001]
allocations ('default', 'fanout direct/1024/256', 'branch'): [0.0001]
allocations ('default', 'fanout direct/1024/256', 'main'): [0.0001]
allocations ('default', 'fanout direct/1024/256', 'release'): [0.0001]
allocations ('default', 'fanout direct/1048576/1', 'branch'): [2.0041]
allocations ('default', 'fanout direct/1048576/1', 'main'): [2.0041]
allocations ('default', 'fanout direct/1048576/1', 'release'): [2.0041]
allocations ('default', 'fanout direct/1048576/16', 'branch'): [2.0164]
allocations ('default', 'fanout direct/1048576/16', 'main'): [2.0164]
allocations ('default', 'fanout direct/1048576/16', 'release'): [2.0164]
allocations ('default', 'fanout direct/1048576/256', 'branch'): [2.2031]
allocations ('default', 'fanout direct/1048576/256', 'main'): [2.2031]
allocations ('default', 'fanout direct/1048576/256', 'release'): [2.2031]
allocations ('default', 'fanout direct/16384/256', 'branch'): [0.0004]
allocations ('default', 'fanout direct/16384/256', 'main'): [0.0004]
allocations ('default', 'fanout direct/16384/256', 'release'): [0.0004]
allocations ('default', 'fanout direct/2049/256', 'branch'): [0.0001]
allocations ('default', 'fanout direct/2049/256', 'main'): [0.0001]
allocations ('default', 'fanout direct/2049/256', 'release'): [0.0001]
allocations ('default', 'fanout direct/2050/256', 'branch'): [0.0001]
allocations ('default', 'fanout direct/2050/256', 'main'): [0.0001]
allocations ('default', 'fanout direct/2050/256', 'release'): [0.0001]
allocations ('default', 'fanout direct/65536/1', 'branch'): [2.0]
allocations ('default', 'fanout direct/65536/1', 'main'): [2.0]
allocations ('default', 'fanout direct/65536/1', 'release'): [2.0]
allocations ('default', 'fanout direct/65536/16', 'branch'): [2.0001]
allocations ('default', 'fanout direct/65536/16', 'main'): [2.0001]
allocations ('default', 'fanout direct/65536/16', 'release'): [2.0001]
allocations ('default', 'fanout direct/65536/256', 'branch'): [2.0015]
allocations ('default', 'fanout direct/65536/256', 'main'): [2.0015]
allocations ('default', 'fanout direct/65536/256', 'release'): [2.0015]
allocations ('default', 'fanout shared/1024/256', 'branch'): [0.0001]
allocations ('default', 'fanout shared/1024/256', 'main'): [0.0001]
allocations ('default', 'fanout shared/1024/256', 'release'): [0.0001]

## shift (aligned, median over placements of median over rounds)

| case | main | branch | release | branch worst placement | release worst placement |
| --- | --- | --- | --- | --- | --- |
| built/1024/1 | 33 | +0.7% | +0.6% | +1.4% | +3.3% |
| built/1024/16 | 38.2 | +2.1% | +4.2% | +5.2% | +7.8% |
| built/125/1 | 22.7 | +0.4% | +4.5% | +3.0% | +7.9% |
| built/125/16 | 21.4 | -0.9% | +5.8% | +0.8% | +11.7% |
| built/16/1 | 22.2 | -0.0% | +3.4% | +1.4% | +3.7% |
| built/16/16 | 18.9 | +0.9% | +5.1% | +3.1% | +6.9% |
| direct/1024/1 | 32.5 | +0.6% | +1.5% | +1.9% | +5.5% |
| direct/1024/16 | 38.5 | +0.4% | +1.6% | +2.2% | +3.0% |
| direct/125/1 | 22.7 | -0.0% | +4.4% | +2.2% | +6.4% |
| direct/125/16 | 21.3 | +2.4% | +7.5% | +4.9% | +9.6% |
| direct/16/1 | 21.9 | +1.1% | +5.7% | +3.5% | +6.3% |
| direct/16/16 | 18.1 | +2.8% | +6.4% | +3.9% | +9.9% |
| shared/1024/1 | 32.5 | +1.4% | +1.7% | +3.6% | +3.9% |
| shared/1024/16 | 38.2 | +1.9% | +4.0% | +3.3% | +11.0% |
| shared/125/1 | 22.7 | +0.7% | +4.7% | +7.7% | +5.0% |
| shared/125/16 | 21.4 | +0.1% | +4.3% | +3.7% | +7.8% |
| shared/16/1 | 22.2 | -0.0% | +3.2% | +1.8% | +3.7% |
| shared/16/16 | 18 | +2.5% | +5.5% | +5.6% | +7.5% |

## instructions and cycles per unit

| case | build kind | main | branch | release |
| --- | --- | --- | --- | --- |
| leases frozen | aligned | 235.0 i, 215.8 c | 160.0 i, 157.4 c | 160.0 i, 158.3 c |
| leases frozen | default | 229.0 i, 207.5 c | 153.0 i, 157.7 c | 153.0 i, 160.6 c |
| leases plain | aligned | 143.0 i, 110.4 c | 111.0 i, 93.9 c | 111.0 i, 93.7 c |
| leases plain | default | 140.0 i, 110.3 c | 107.0 i, 91.9 c | 107.0 i, 95.0 c |
| micro acquire | aligned | 346.0 i, 157.7 c | 291.0 i, 138.2 c | 290.0 i, 136.9 c |
| micro acquire | default | 341.0 i, 156.0 c | 287.0 i, 136.8 c | 285.0 i, 130.1 c |
| micro fence | aligned | 141.0 i, 76.9 c | 120.0 i, 27.6 c | 120.0 i, 27.5 c |
| micro fence | default | 137.0 i, 76.0 c | 113.0 i, 30.0 c | 113.0 i, 33.6 c |
| micro read | aligned | 71.0 i, 19.3 c | 71.0 i, 16.3 c | 71.0 i, 16.3 c |
| micro read | default | 67.0 i, 21.1 c | 67.0 i, 20.9 c | 67.0 i, 30.5 c |
| micro take_front | aligned | 450.0 i, 160.9 c | 407.0 i, 145.2 c | 407.0 i, 146.5 c |
| micro take_front | default | 443.0 i, 149.2 c | 401.0 i, 139.5 c | 401.0 i, 138.4 c |
