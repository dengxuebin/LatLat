@echo off
setlocal EnableExtensions
chcp 65001 >nul
title LatLat - GitHub Release

set "REPO_URL=https://github.com/dengxuebin/LatLat.git"
set "BRANCH=latlat/identity-migration"
set "TAG="
set "VERSION="

rem Cargo.toml puts [package].version before dependency versions. Keep only the first match.
for /f "tokens=3 delims= " %%V in ('findstr /b /c:"version = " "%~dp0Cargo.toml"') do if not defined VERSION set "VERSION=%%~V"
if not defined VERSION (
  echo [ERROR] Cannot read the package version from Cargo.toml.
  goto :failed
)
set "TAG=v%VERSION%"

where git >nul 2>&1
if errorlevel 1 (
  echo [ERROR] Git for Windows is not installed or git.exe is not in PATH.
  echo Install Git for Windows, then run this file again.
  goto :failed
)

set "WORK=%TEMP%\LatLat-GitHub-Release-%RANDOM%-%RANDOM%"
echo.
echo LatLat %TAG% - publish to GitHub
echo --------------------------------
echo Branch: %BRANCH%
echo Tag:    %TAG%
echo Package version: %VERSION%
echo.
echo Cloning the already-tested GitHub branch...
git clone --depth 1 --branch "%BRANCH%" "%REPO_URL%" "%WORK%"
if errorlevel 1 goto :failed

git -C "%WORK%" fetch --tags --quiet
if errorlevel 1 goto :failed
git -C "%WORK%" show-ref --verify --quiet "refs/tags/%TAG%"
if not errorlevel 1 (
  echo [ERROR] Tag %TAG% already exists. No files were changed and it was not overwritten.
  goto :failed
)

echo Creating and pushing the release tag...
rem Set tagger identity for this command only; do not change the user's global Git config.
git -C "%WORK%" -c user.name="LatLat Release Bot" -c user.email="latlat-release@users.noreply.github.com" tag -a "%TAG%" -m "LatLat %TAG%"
if errorlevel 1 goto :failed
git -C "%WORK%" push origin "refs/tags/%TAG%"
if errorlevel 1 goto :failed

echo.
echo [SUCCESS] Release tag %TAG% has been pushed.
echo GitHub Actions will now build and publish the official release ZIP and SHA256SUMS.txt.
echo Open the Actions page to follow the release:
start "" "https://github.com/dengxuebin/LatLat/actions"
goto :done

:failed
echo.
echo [FAILED] GitHub release was not published.
echo Check the message above. For push failures, also check your GitHub login and repository write permission.
:done
if defined WORK if exist "%WORK%" rmdir /s /q "%WORK%" >nul 2>&1
echo.
pause
endlocal
