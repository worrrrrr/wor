# WOR Workspace Architecture

เอกสารนี้กำหนดสถาปัตยกรรม ขอบเขตความรับผิดชอบ และแนวทางพัฒนาของแต่ละ Crate ใน WOR Workspace

AI Agent ต้องอ่านเอกสารนี้ก่อนสร้าง Crate ใหม่ แก้ไขโครงสร้าง หรือพัฒนาความสามารถที่เกี่ยวข้องกับหลาย Crates

## Architecture Principles

1. แต่ละ Crate ต้องมีหน้าที่ชัดเจนและไม่ซ้ำซ้อนกับ Crate อื่น
2. แยกความสามารถตามขอบเขตของงาน ไม่ใช่แยกทุกฟังก์ชันเป็น Crate
3. ใช้ Rust สำหรับ Business Logic และ System Logic
4. ใช้ Public API เป็นช่องทางให้ Crate อื่นเรียกใช้งาน
5. หลีกเลี่ยง Circular Dependencies
6. ไม่สร้าง Abstraction ที่ยังไม่มีความจำเป็น
7. ทุกความสามารถต้องสามารถทดสอบได้
8. อ่านเอกสารและโค้ดเดิมก่อนเริ่มพัฒนาเสมอ
9. ห้ามสร้าง Standalone Crate ใหม่ หากไม่มีชื่อและ Material Icon Theme association ที่เหมาะสมตามกฎของ Workspace

---

## Shared Application Layer

- `app` เป็นเจ้าของ Application Services ที่ทุก Interface ใช้ร่วมกัน: `Workbench`, Validation, SQLite Persistence, Provider Adapters และ Tool Authorization
- `models` เก็บเฉพาะ Data Models และ Events; ต้องไม่พึ่ง `app` หรือ UI Crate
- Interface (`cli`, `apps/desktop`, `apps/server`) เรียกผ่าน `app`; Reusable Library ต้องไม่พึ่ง Application
- `security` เป็นเจ้าของ Deny-by-default Tool Policy; `command` เป็นเจ้าของ Tool Metadata/Registry; `app` บังคับใช้ Policy ก่อน Execute Tool เสมอ
- `apps/web` เป็น Presentation Layer ที่เรียก Rust API เท่านั้น ไม่มี Business Logic ใน TypeScript

---

## Crate Responsibilities

### agent — AI Agents and Orchestration

หน้าที่:
- จัดการวงจรการทำงานของ AI Agent
- วางแผนและแบ่งงานออกเป็นขั้นตอน
- ประสานงานระหว่าง Agent หลายตัว
- จัดการ Tool Calling
- ติดตามสถานะและผลลัพธ์ของ Agent
- รองรับ Agent ที่มีบทบาทและความสามารถแตกต่างกัน

ไม่ควรรับผิดชอบ:
- การจัดการหน้าต่าง Desktop
- การจัดเก็บข้อมูลพื้นฐานของระบบ
- การคำนวณทางคณิตศาสตร์เฉพาะทาง

### app — Shared Application Services

หน้าที่:
- เป็น Application Service Layer ที่ทุก Interface (Desktop, TUI, Web) เรียกใช้ร่วมกัน
- จัดการ Agent, Conversation, Message, Provider Settings และ Application Settings
- จัดการ Persistence (SQLite) และ Validation
- เผยแพร่ Application Events ให้ Interface ที่ subscribe
- ขึ้นตรงต่อ `wor-models` เท่านั้น; ไม่พึ่งพา UI หรือ Transport

ข้อกำหนด:
- UI ต้องเรียกผ่าน Public API ของ crate นี้ ไม่เปิด connection ฐานข้อมูลเอง
- ห้ามใส่ UI, HTTP, หรือ platform-specific logic ใน crate นี้
- Multi-step writes ต้องอยู่ใน transaction

ไอคอน: โฟลเดอร์ `app` → `folder-app` (Material Icon Theme 5.40.0)

### astro — Astronomy and Astrodynamics

หน้าที่:
- คำนวณทางดาราศาสตร์
- คำนวณตำแหน่งดาวและวัตถุท้องฟ้า
- แปลงระบบพิกัดทางดาราศาสตร์
- คำนวณเวลา เช่น Julian Date
- คำนวณเหตุการณ์ทางดาราศาสตร์
- Bazi ,Jyotisha ,Western,HumanDesign 
- รองรับ Astrodynamics เมื่อมีการพัฒนา

ข้อกำหนด:
- ใช้สูตรและอัลกอริทึมที่มีแหล่งอ้างอิง
- ระบุหน่วยของค่าที่คำนวณอย่างชัดเจน
- แยก Mathematical Logic ออกจาก I/O
- มี Unit Tests เทียบกับข้อมูลอ้างอิง

### auto — Automation and Workflows

หน้าที่:
- สร้างและจัดการ Workflow
- กำหนดลำดับการทำงานของ Task
- รองรับเงื่อนไขและการแตกแขนง
- จัดการ Trigger และ Scheduled Tasks
- เชื่อมต่อความสามารถจาก Crate อื่นเข้าด้วยกัน

### calc — Mathematics and Calculation

หน้าที่:
- ประมวลผลนิพจน์ทางคณิตศาสตร์
- แก้สมการ
- คำนวณพหุนาม
- Differential และ Integral Calculus
- Linear Algebra
- Numerical Methods
- Symbolic Mathematics

ข้อกำหนด:
- แยก Parser, Expression, Solver และ Numerical Algorithms
- ให้ความสำคัญกับความถูกต้องทางคณิตศาสตร์
- รองรับ Error Handling ที่ชัดเจน
- มี Tests สำหรับกรณีปกติและกรณีขอบ

### cli — Command-line Application

หน้าที่:
- เป็น Entry Point สำหรับการใช้งาน WOR ผ่าน Terminal
- รับ Arguments และ Options
- แสดงผลลัพธ์แก่ผู้ใช้
- เรียกใช้ความสามารถจาก Crate อื่น

ข้อกำหนด:
- ไม่ใส่ Business Logic จำนวนมากไว้ใน CLI
- ส่งต่องานให้ Crate ที่รับผิดชอบโดยตรง

### command — Command Definitions and Execution

หน้าที่:
- กำหนดรูปแบบ Command
- จัดการ Command Registration
- ตรวจสอบ Arguments
- เรียกใช้ Command Handler
- ส่งคืนผลลัพธ์และข้อผิดพลาด

### context — Execution and Agent Context

หน้าที่:
- จัดการ Context ของการทำงาน
- เก็บข้อมูลประกอบการทำงานของ Agent
- จัดการ Message และ Conversation Context
- จัดการ Attachment Metadata และความสัมพันธ์กับ Message
- จัดการ Context ที่ต้องส่งให้ Model

ข้อกำหนด:
- แยก Metadata ออกจากเนื้อหาไฟล์จริง
- ไม่ควรเก็บไฟล์ขนาดใหญ่ไว้ใน Context โดยตรง
- ออกแบบให้ Context สามารถตรวจสอบและจัดการวงจรชีวิตได้

### core — Shared Foundations

หน้าที่:
- Shared Types
- Common Errors
- Common Traits
- Shared Utilities
- Primitive Types
- ความสามารถพื้นฐานที่หลาย Crates ต้องใช้งานร่วมกัน

ข้อกำหนด:
- ต้องไม่กลายเป็นที่รวม Business Logic ทุกอย่าง
- ไม่สร้าง Dependency ไปยัง Crate ระดับสูง
- เก็บเฉพาะสิ่งที่เป็นพื้นฐานและใช้ร่วมกันจริง

### desktop — Desktop Application

หน้าที่:
- เป็น Desktop Application ของ WOR
- จัดการ Application Lifecycle
- เชื่อมต่อ Native UI กับ Rust Backend
- จัดการ Window และ Desktop Events
- เชื่อมต่อความสามารถจาก Crate อื่น

ข้อกำหนด:
- ไม่ย้าย Business Logic จาก Crate อื่นมาไว้ที่นี่
- UI ทำหน้าที่แสดงผลและรับ Input
- การประมวลผลหลักอยู่ใน Rust Backend

### models — Shared Data Models and Schemas

หน้าที่:
- กำหนดโครงสร้างข้อมูลกลาง
- Data Transfer Objects
- Serialization และ Deserialization Schemas
- Shared Request และ Response Types
- Model Metadata และ Configuration Structures

ข้อกำหนด:
- กำหนด Schema ให้ชัดเจน
- หลีกเลี่ยงการผูก Data Model กับ UI Framework
- ไม่ใส่ Business Logic ลงใน Data Models โดยไม่จำเป็น

### scripts — Scripting Support

หน้าที่:
- รองรับการเขียนและเรียกใช้ Scripts
- จัดการ Script Execution
- จัดการ Script Inputs และ Outputs
- รองรับ Scripting Runtime เมื่อมีการเลือกเทคโนโลยีที่เหมาะสม

ข้อกำหนด:
- คำนึงถึง Security และ Execution Isolation
- ไม่อนุญาตให้ Script เข้าถึงทรัพยากรโดยไม่มีการควบคุม

### security — Security and Permissions

หน้าที่:
- จัดการ Permission Policies
- ตรวจสอบสิทธิ์การทำงาน
- กำหนดขอบเขตการเข้าถึงทรัพยากร
- ควบคุมการเรียกใช้ Tools และ Commands
- รองรับ Security Policies สำหรับ Agent และ Scripts

ข้อกำหนด:
- ใช้หลัก Least Privilege
- ปฏิเสธการเข้าถึงเมื่อไม่สามารถตรวจสอบสิทธิ์ได้
- แยก Authentication ออกจาก Authorization เมื่อมีการพัฒนา

---

## Development Rules

ก่อนเริ่มพัฒนาความสามารถใด ๆ Agent ต้อง:

1. ตรวจสอบว่า Crate ที่รับผิดชอบมีอยู่แล้วหรือไม่
2. อ่าน README และ Source Code ของ Crate ที่เกี่ยวข้อง
3. ตรวจสอบ Dependencies และ Public API
4. กำหนดขอบเขตของงานก่อนลงมือเขียน
5. เขียน Implementation ใน Crate ที่เหมาะสม
6. เพิ่ม Tests สำหรับความสามารถใหม่
7. อัปเดต Documentation ให้ตรงกับ Implementation จริง

## New Crate Policy

ห้ามสร้าง Crate ใหม่เพียงเพราะต้องการแยกฟังก์ชันออกจากกัน

Crate ใหม่จะเกิดขึ้นได้เมื่อ:
- มีความรับผิดชอบที่แยกจาก Crate เดิมอย่างชัดเจน
- มี Public API หรือขอบเขตการทำงานที่สมเหตุสมผล
- มีชื่อที่สื่อความหมาย
- มี Built-in Material Icon Theme `specific` folder association ที่ตรงกับความหมาย

หากไม่ผ่านเงื่อนไข ให้เพิ่มเป็น Module ภายใน Crate ที่เหมาะสมแทน

## Important Rule

เอกสารนี้เป็นข้อกำหนดด้านสถาปัตยกรรม ไม่ใช่คำสั่งให้สร้างทุกความสามารถทันที

Agent ต้องพิจารณาโค้ดที่มีอยู่ก่อนเสมอ ห้ามสร้างไฟล์หรือระบบซ้ำซ้อน และห้ามอ้างว่าความสามารถใดเสร็จสมบูรณ์หากยังไม่มี Implementation และ Tests รองรับ