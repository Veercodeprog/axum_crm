
-- ============================================
-- 1. USERS (6 records)
-- ============================================

INSERT INTO users (name, email, password_hash, role)
VALUES
('John Smith', 'john@example.com', '$2b$12$demo_hash_1', 'admin'),
('Sarah Johnson', 'sarah@example.com', '$2b$12$demo_hash_2', 'member'),
('Michael Brown', 'michael@example.com', '$2b$12$demo_hash_3', 'member'),
('Emily Davis', 'emily@example.com', '$2b$12$demo_hash_4', 'member'),
('David Wilson', 'david@example.com', '$2b$12$demo_hash_5', 'admin'),
('Olivia Taylor', 'olivia@example.com', '$2b$12$demo_hash_6', 'member');


-- ============================================
-- 2. LEADS (8 records)
-- ============================================

INSERT INTO leads
(name, company, email, phone, source, stage, status)
VALUES
('Robert Miller', 'TechNova Solutions', 'robert@technova.com',
 '+1-555-1001', 'Website', 'New', 'Active'),

('Jessica White', 'CloudBridge Inc', 'jessica@cloudbridge.com',
 '+1-555-1002', 'Referral', 'Contacted', 'Active'),

('Daniel Harris', 'DataSphere', 'daniel@datasphere.com',
 '+1-555-1003', 'Social Media', 'Qualified', 'Active'),

('Sophia Martin', 'NextGen Technologies', 'sophia@nextgen.com',
 '+1-555-1004', 'Email', 'New', 'Active'),

('James Anderson', 'BluePeak Systems', 'james@bluepeak.com',
 '+1-555-1005', 'Cold Call', 'Unqualified', 'Inactive'),

('Emma Thomas', 'BrightPath Ltd', 'emma@brightpath.com',
 '+1-555-1006', 'Referral', 'Qualified', 'Active'),

('William Garcia', 'InnovateX', 'william@innovatex.com',
 '+1-555-1007', 'Website', 'Contacted', 'Active'),

('Ava Martinez', 'FutureWorks', 'ava@futureworks.com',
 '+1-555-1008', 'Other', 'New', 'Active');


-- ============================================
-- 3. CUSTOMERS (6 records)
-- ============================================

INSERT INTO customers
(name, company, email, phone, notes)
VALUES
('Alice Cooper', 'Acme Technologies', 'alice@acme.com',
 '+1-555-2001', 'Interested in enterprise CRM solutions.'),

('Mark Thompson', 'GlobalSoft', 'mark@globalsoft.com',
 '+1-555-2002', 'Existing customer. Interested in premium plan.'),

('Rachel Green', 'GreenTech', 'rachel@greentech.com',
 '+1-555-2003', 'Looking for automation and analytics.'),

('Peter Parker', 'WebSolutions', 'peter@websolutions.com',
 '+1-555-2004', 'Needs a custom backend integration.'),

('Laura Wilson', 'SmartSystems', 'laura@smartsystems.com',
 '+1-555-2005', 'Potential long-term enterprise customer.'),

('Chris Evans', 'Nova Digital', 'chris@novadigital.com',
 '+1-555-2006', 'Interested in a yearly subscription.');


-- ============================================
-- 4. DEALS (8 records)
-- ============================================

INSERT INTO deals
(name, customer_id, amount, stage, expected_close)
VALUES
('Enterprise CRM Implementation', 1, 25000,
 'Negotiation', '2027-01-15'),

('GlobalSoft Annual Subscription', 2, 12000,
 'Won', '2026-12-20'),

('GreenTech Automation Project', 3, 18000,
 'Proposal', '2027-02-10'),

('WebSolutions Backend Integration', 4, 8500,
 'Qualified', '2027-01-25'),

('SmartSystems Enterprise Package', 5, 45000,
 'New', '2027-03-15'),

('Nova Digital Annual Contract', 6, 15000,
 'Won', '2026-12-28'),

('CRM Migration Project', 1, 10000,
 'Lost', '2026-11-30'),

('Analytics Dashboard Development', 3, 22000,
 'Negotiation', '2027-02-20');


-- ============================================
-- 5. ACTIVITIES (8 records)
-- ============================================

INSERT INTO activities
(title, related_to, activity_type, due_at, status, notes, created_by)
VALUES
('Follow up with Acme Technologies',
 'Customer #1', 'Call', '2026-12-10 10:00:00+05:30',
 'Pending', 'Discuss enterprise CRM pricing.', 1),

('Product Demo for GlobalSoft',
 'Customer #2', 'Meeting', '2026-12-11 11:30:00+05:30',
 'Completed', 'Successfully demonstrated CRM features.', 2),

('Send GreenTech Proposal',
 'Customer #3', 'Email', '2026-12-12 09:00:00+05:30',
 'Pending', 'Send the automation project proposal.', 3),

('Backend Requirements Discussion',
 'Customer #4', 'Meeting', '2026-12-13 14:00:00+05:30',
 'Pending', 'Discuss API integration requirements.', 4),

('Prepare SmartSystems Contract',
 'Customer #5', 'Task', '2026-12-14 16:00:00+05:30',
 'Pending', 'Prepare enterprise contract documentation.', 1),

('Nova Digital Follow-up',
 'Customer #6', 'Call', '2026-12-08 10:00:00+05:30',
 'Completed', 'Confirmed annual subscription.', 5),

('CRM Migration Discussion',
 'Customer #1', 'Meeting', '2026-12-05 12:00:00+05:30',
 'Completed', 'Discussed migration requirements.', 2),

('Prepare Analytics Dashboard',
 'Customer #3', 'Task', '2026-12-15 17:00:00+05:30',
 'Pending', 'Prepare dashboard prototype.', 6);


-- ============================================
-- 6. REPORTS (6 records)
-- ============================================

INSERT INTO reports
(title, date_from, date_to, format, created_by)
VALUES
('Monthly Sales Report',
 '2026-11-01', '2026-11-30', 'PDF', 1),

('Lead Conversion Report',
 '2026-11-01', '2026-12-01', 'CSV', 2),

('Quarterly Revenue Report',
 '2026-10-01', '2026-12-31', 'PDF', 1),

('Customer Acquisition Report',
 '2026-09-01', '2026-12-01', 'CSV', 3),

('Deal Pipeline Report',
 '2026-12-01', '2026-12-09', 'PDF', 4),

('Activity Performance Report',
 '2026-11-01', '2026-12-09', 'CSV', 5);

