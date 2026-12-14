import { defineConfig } from '@playwright/test';
export default defineConfig({testDir:'./tests',timeout:30000,use:{baseURL:'http://127.0.0.1:1420',browserName:'chromium',channel:'msedge',headless:true,locale:'fr-FR'},workers:1,reporter:'list',webServer:{command:'npm run dev',url:'http://127.0.0.1:1420',reuseExistingServer:true}});
