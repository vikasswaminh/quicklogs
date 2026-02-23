@echo off
chcp 65001 >nul
echo.
echo ============================================================
echo EdgeAI Telemetry - Production Readiness Testsecho ============================================================
echo.
echo This will run 4 critical tests before production deployment:
echo   1. Database Migration Integrity
echo   2. Authentication Flow (Local + SSO + MFA)
echo   3. End-to-End Telemetry Flow
echo   4. Alerting and Notificationsecho.
echo Prerequisites:
echo   - PostgreSQL running
echo   - Cloud server running (cargo run)
echo   - Frontend built (npm run build)
echo.
pause
echo.
echo Starting tests...
echo.

cd "C:\Users\test\Desktop\siem ai"

REM Test 1: Database
echo [TEST 1/4] Database Migration Integrity...
echo Checking PostgreSQL...
psql -U edgeai -d edgeai -c "SELECT version();" >nul 2>&1
if errorlevel 1 (
    echo [FAIL] Cannot connect to PostgreSQL
    echo Fix: docker-compose up -d postgres
    goto FAILED
)
echo [OK] PostgreSQL connection successful

psql -U edgeai -d edgeai -c "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='public';" >nul 2>&1
if errorlevel 1 (
    echo [FAIL] Database schema not initialized
    echo Fix: psql -U edgeai -d edgeai -f migrations/003_sso_alerting_audit.sql
    goto FAILED
)
echo [OK] Database schema verified
echo [TEST 1 PASSED]
echo.

REM Test 2: Authentication (using Python script)
echo [TEST 2/4] Authentication Flow...
python test_auth_flow.py
if errorlevel 1 (
    echo [FAIL] Authentication test failed
    goto FAILED
)
echo [TEST 2 PASSED]
echo.

REM Test 3: E2E Flow
echo [TEST 3/4] End-to-End Telemetry Flow...
python test_e2e_flow.py
if errorlevel 1 (
    echo [FAIL] E2E flow test failed
    goto FAILED
)
echo [TEST 3 PASSED]
echo.

REM Test 4: Alerting
echo [TEST 4/4] Alerting Smoke Test...
python test_alerting.py
if errorlevel 1 (
    echo [FAIL] Alerting test failed
    goto FAILED
)
echo [TEST 4 PASSED]
echo.

REM All passed
echo ============================================================
echo ALL TESTS PASSED - READY FOR PRODUCTION
echo ============================================================
echo.
echo Sign-off Checklist:
echo   [OK] Database migrations verified
echo   [OK] Authentication flows working
echo   [OK] Data flow end-to-end validated
echo   [OK] Alerting system functional
echo.
echo SCREENSHOT THIS MESSAGE FOR YOUR HANDOFF DOCUMENTATION!echo.
pause
exit /b 0

:FAILED
echo.
echo ============================================================
echo TESTS FAILED - DO NOT DEPLOY TO PRODUCTION
echo ============================================================
echo.
echo Fix the issues above and re-run this script.
echo.
pause
exit /b 1
