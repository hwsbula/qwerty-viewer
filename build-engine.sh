#!/bin/sh
# Build the unmodified official FFmpeg release with only camera-viewing components.
set -eu
cd "$(dirname "$0")"
ARCH=${1:-arm64}
case "$ARCH" in
  arm64) SOURCE=engine-source/ffmpeg-9.1; EXTRA= ;;
  x86_64)
    SOURCE=engine-source/intel/ffmpeg-9.1
    if [ ! -d "$SOURCE" ]; then
      mkdir -p engine-source/intel
      tar -xf engine-source/ffmpeg-9.1.tar.xz -C engine-source/intel
    fi
    EXTRA="--enable-cross-compile --disable-x86asm"
    ;;
  *) exit 2 ;;
esac
if [ ! -d "$SOURCE" ]; then
  mkdir -p "$(dirname "$SOURCE")"
  tar -xf engine-source/ffmpeg-9.1.tar.xz -C "$(dirname "$SOURCE")"
fi
if [ "$ARCH" != "$(uname -m)" ]; then
  EXTRA="$EXTRA --enable-cross-compile"
fi
cd "$SOURCE"
MACOSX_DEPLOYMENT_TARGET=11.0 ./configure \
  --disable-everything --disable-autodetect --disable-doc --disable-debug \
  --disable-shared --enable-static --enable-ffmpeg --disable-ffplay --disable-ffprobe \
  --enable-pthreads --enable-network --enable-securetransport \
  --enable-protocol=pipe,file,http,https,tcp,tls,udp,rtp,crypto,httpproxy \
  --enable-demuxer=rtsp,rtp,hls,mpegts,mov,mjpeg,matroska,flv \
  --enable-decoder=h264,hevc,mjpeg,mpeg4,vp8,vp9,png,mpeg2video \
  --enable-parser=h264,hevc,mpeg4video,mjpeg,vp8,vp9,mpegvideo \
  --enable-filter=scale,pad,fps,format,null,buffer,buffersink \
  --enable-encoder=rawvideo --enable-muxer=rawvideo --enable-swscale \
  --arch="$ARCH" --target-os=darwin --cc=clang $EXTRA \
  --extra-cflags="-arch $ARCH -mmacosx-version-min=11.0" \
  --extra-ldflags="-arch $ARCH -mmacosx-version-min=11.0"
MACOSX_DEPLOYMENT_TARGET=11.0 make -j8 ffmpeg
