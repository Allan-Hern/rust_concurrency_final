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

Though I reached out to several other peers I was only able to get a reply from one individual, I thank Ana Garcia Suarez for her insights on the problem. 

She utilized a better method to analyze the program than I had, instead of only combing through the code to understand she utilized the build in tests to assess the various aspects of the codebase to fix, I neglected to do this before creating my solution and only cameback to fix issues after I created my initial commits. 

I can appreciate that her approach was very scientific in nature and its insightful to see how I might approach a project like this in the future.

Overall She came to similar conclusions to the issues I found, and implimented similar solutions such as the stop condition being changed to when the queue is empty and arrivals being closed. 

I also recevied a reply from Arly Garcia, who used a similar method to ana utilizing the tests to find where the problems where and then writing new tests to account for those issues in her fixes. she also identified the worker bottle-neck that stopped other workers from doing tasks, as well as the application stopping when it shouldn't and, the going over budget due to a miss-match in where the budget was allocated


## 4. Reflections ##

to begin with the project I had some trouble, initially it was quite overwhelming having a project handed off and I struggled to analyze what I was looking at. However after reviewing the code more piece by piece and consulting the read me and client document I was able to find some of the primary issues that held this project back. Though I'm unsure how I'd approach the FIFO issue, currently my code looks for best fit over strick FIFO, and while that makes it so we aren't hanging on high cost jobs it does mean we can pass over them multiple times. It would perhaps be more fair to impliment an age-limit on jobs so that we don't pass them over after x-amount of times but I'm not sure how I'd impliment that. 

For now this solution seems to work, I think that high cost jobs being passed over causes the solution to be slightly slower than baseline in some cases, I've ran the test comparison with baseline multiple times and come to different results from slight slower to much faster, I assume it has to do with the timing on us getting certain jobs. But overall I think this optimizes the solution better than the junior dev had it prior

after comparison with my peers I find I took what I might call a brute force method to fixing this codebase. Rather than using the tools at my disposal. In the future I could certainly disect tests instead to find problems and work backwards from there. This way I waste less time diagnosing the codebase through simply reading it and instead I can instantly get an Idea of what is wrong. 