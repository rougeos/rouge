#!/bin/sh
# How the clips of tests/clips were made, once: run in a throwaway Debian
# container, in an empty folder mounted at /c. Each .b64 is one file of its
# output; the pictures' checksums in session.rs are of ffmpeg's own decode.
set -e
apt-get update -qq >/dev/null; DEBIAN_FRONTEND=noninteractive apt-get install -y -qq ffmpeg >/dev/null 2>&1
cd /c
ffmpeg -version | head -1 > version.txt
src() { echo "-f lavfi -i testsrc2=size=$1:rate=$2:duration=$3"; }
enc() { ffmpeg -loglevel error -y $(src $1 30 $2) -vf format=$3 -an $4 -f $5 $6; }
enc 64x48 0.3 yuv420p "-c:v libx264 -preset veryslow -crf 30 -x264-params bframes=3:b-adapt=0:aud=1:repeat-headers=1:keyint=30" h264 h264-b.h264
enc 64x48 0.2 yuv420p10le "-c:v libx264 -preset slow -crf 30 -x264-params bframes=2:aud=1:repeat-headers=1" h264 h264-10.h264
enc 64x48 0.1 yuv444p "-c:v libx264 -preset slow -crf 30 -x264-params aud=1:repeat-headers=1" h264 h264-444.h264
enc 64x48 0.3 yuv420p "-c:v libx265 -preset veryslow -crf 30 -x265-params bframes=3:b-adapt=0:aud=1:repeat-headers=1:log-level=error:wpp=0:info=0" hevc hevc.h265
enc 64x48 0.2 yuv420p10le "-c:v libx265 -preset slow -crf 30 -x265-params aud=1:repeat-headers=1:log-level=error:wpp=0:info=0" hevc hevc-10.h265
ffmpeg -loglevel error -y -f lavfi -i "sine=frequency=1000:duration=0.25:sample_rate=48000" -ac 2 -c:a aac -b:a 64k -f adts aac.aac
for f in h264-b.h264 hevc.h265 h264-444.h264; do ffmpeg -loglevel error -y -i $f -pix_fmt yuv420p -f rawvideo ${f%.*}.yuv; done
ffmpeg -loglevel error -y -i h264-10.h264 -pix_fmt yuv420p10le -f rawvideo h264-10.yuv
ffmpeg -loglevel error -y -i hevc-10.h265 -pix_fmt yuv420p10le -f rawvideo hevc-10.yuv
ffmpeg -loglevel error -y -i aac.aac -f f32le aac.f32
ls -l
# Interlaced, in the same container as the above.
for o in tff bff; do
  ffmpeg -loglevel error -y $(src 64x64 60 0.2) -vf interlace=scan=$o:lowpass=off,format=yuv420p -an -c:v libx264 -preset slow -crf 30 -x264-params $o=1:bframes=2:b-adapt=0:aud=1:repeat-headers=1 -f h264 h264-$o.h264
  ffmpeg -loglevel error -y -i h264-$o.h264 -pix_fmt yuv420p -f rawvideo h264-$o.yuv
done
# Surround: by Fraunhofer's encoder (libfdk_aac, in Fedora's ffmpeg and not in
# Debian's), so that the order is not checked by the decoder's own project.
# Run there: s51 takes the first six of these tones, s71 and s71w all eight.
t() { echo "0.2*sin(2*PI*$1*t)"; }
six="$(t 400)|$(t 700)|$(t 1000)|$(t 60)|$(t 1600)|$(t 2200)"
if ffmpeg -hide_banner -encoders | grep -q libfdk_aac; then
  for c in "s51 5.1 $six" "s71 7.1 $six|$(t 2800)|$(t 3400)" "s71w 7.1(wide) $six|$(t 2800)|$(t 3400)"; do
    set -- $c
    ffmpeg -loglevel error -y -f lavfi -i "aevalsrc=exprs=$3:c=$2:s=48000:d=0.2" -c:a libfdk_aac -b:a 256k -f adts $1.aac
  done
fi
