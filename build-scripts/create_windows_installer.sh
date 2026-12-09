# Copyright (c) 2024, Miguel A. Baldi Hörlle <miguel.horlle@gmail.com>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

docker rm setup
echo "Creating INNO Setup container..."
docker container create --security-opt seccomp=unconfined --security-opt apparmor=unconfined --name setup amake/innosetup setup.iss
echo "Copying contents to container..."
docker cp ./package setup:/work/
docker cp data/images/krust.ico setup:/work/krust.ico
cp setup.iss{,.bak}
source version.sh
export MY_VERSION="$GIT_TAG_LATEST"
#if [ "$MY_VERSION" == "" ]; then
#    echo "Tag not found, falling back to revision"
#    MY_VERSION="r$(git rev-list --count HEAD).$(git rev-parse --short HEAD)"
#fi
echo "Setting up version [$MY_VERSION] ..."
sed -i "s/MY_VERSION/$MY_VERSION/g" setup.iss
cat setup.iss
docker cp setup.iss setup:/work/
iconv -f utf8 -t iso8859-1 COPYING > LICENSE
docker cp LICENSE setup:/work/LICENSE
echo "Starting setup creation..."
docker start -i -a setup
docker cp setup:/work/Output/. .
docker rm setup
mv -f setup.iss.bak setup.iss
zip -r package.zip package
