## 0. Perplexity ##

As a senior developer I was given this repo with the task of refactoring code from the previous junior dev. In this case we have an application that takes jobs and dispatches workers to handle them, we have a maximum budget specified by the client, in this case 100 split between IO and CPU jobs, which require 10 and 35 points respectively to allocate. 

we must ensure that jobs are not allocated over budget and that we are able to handle multiple jobs at once. 

the code present handles some of these problems, however some modifications were needed to improve the efficiency of the solution 

## 1. Comprehension ##

As I observed in solutions.rs the main problems stemming from the previous developers code were as follows:

1) the FIFO system implimented with no way to bypass in case the first job was over budget 

2) the way that budget is allocated allows us to go over budget since we dispatch jobs before we allocate budget to them so we can go over budget on dispatch

3) The app was closing before all jobs were done, this is due to finishing all current jobs before new jobs could arrive, so while the producer wasn't finished we quit processing jobs

4) instead of using the available variables from the Client we hard coded the budget, fine if we keep the 100 budget but it would be better to utilize the variables given instead of hardcoding

5) in run_workers the lock is held by a single worker because the lock guard stays alive while completing a job. this causes one worker to prevent others frm receiving work since it maintains the lock.

## 2. Engagement ##

To fix the issues present in the application I've implimented the following changes:

1) Instead of strict FIFO we instead utilize a system that scans the stack starting from first job and looking for one that will fit the current budget, this way we do not hang on jobs that go over budget. While this may cause high-cost jobs to be passed over multiple times it ensure we are not waiting on low cost jobs because of high cost ones.

2) instead of allocating in on_start we instead allocate budget in on_dispatch. this way we will not start jobs we do not dispatch jobs we do not have budget for yet. 

3) changed the variables here, we only need to wait on E and Z, or more specifically, until the producer stops and the current queue is empty. if both are true then all jobs are completed and we can stop.

4) Instead of hard coding we import CPU_BUDGET from client::workload and use that as our max budget with the difference being obtained from c.cpu_reserved to determine our current available budget

5) to fix this issue I implimented a seperate loop so that workers recieve a job, then release the mutex before starting work, so that other workers are not prevented from taking jobs.

## 3. Discourse ##



## 4. Reflections ##

to begin with the project I had some trouble, initially it was quite overwhelming having a project handed off and I struggled to analyze what I was looking at. However after reviewing the code more piece by piece and consulting the read me and client document I was able to find some of the primary issues that held this project back. 

if I were to apporach such a project again I believe I'd have an easier time picking out issues, overall my problem with rust has been its striking differences between the languages I have coded in before. Over the duration of this course it has become easier at least to pick apart rust code and to find resources online that can assist in my understanding. 